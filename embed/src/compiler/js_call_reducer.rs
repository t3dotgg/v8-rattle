// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-call-reducer.cc, src/compiler/js-call-reducer.h
// What libv8.so has in another form than src/compiler/js_call_reducer.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, __policy_func_117, function_5};
use crate::lib::optional::OptionalFnFunction_18;
use crate::lib::tuple::{TupleEffect, TupleNumber};
use crate::src::base::logging::unreachable;

impl TryCatchBuilder0 {
    #[inline]
    pub unsafe fn catch(
        this: *mut Self,
        catch_body: *const function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)>>,
    ) {
        let mut handler_exception = TNode::<Object>::new();
        let mut handler_effect = Effect::new(ptr::null_mut());
        let mut handler_control = Control::new(ptr::null_mut());
        rt::local!(
            GraphAssemblerLabel0,
            continuation = GraphAssembler::make_label((*this).gasm as *mut GraphAssembler)
        );
        // Try.
        {
            let mut catch_scope = rt::room!(CatchScope);
            CatchScope::inner(
                &raw mut catch_scope,
                GraphAssembler::temp_zone((*this).gasm as *const GraphAssembler),
                (*this).gasm as *mut JSGraphAssembler,
            );
            let _catch_scope = rt::guard(&raw mut catch_scope);
            function_6::call(&raw const (*this).try_body);
            GraphAssembler::goto_graph_assembler_label((*this).gasm as *mut GraphAssembler, continuation);
            CatchScope::merge_exceptional_paths(
                &raw mut catch_scope,
                &raw mut handler_exception,
                &raw mut handler_effect,
                &raw mut handler_control,
            );
        }
        // Catch.
        GraphAssembler::initialize_effect_control(
            (*this).gasm as *mut GraphAssembler,
            handler_effect.base.to_node_ptr(),
            handler_control.base.to_node_ptr(),
        );
        function::call_3(catch_body, handler_exception);
        GraphAssembler::goto_graph_assembler_label((*this).gasm as *mut GraphAssembler, continuation);
        GraphAssembler::bind((*this).gasm as *mut GraphAssembler, continuation);
    }
}

impl ForBuilder0 {
    #[inline]
    pub unsafe fn do_(
        this: *mut Self,
        body: *const function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>,
    ) {
        rt::local!(GraphAssemblerLabel0, loop_exit = GraphAssembler::make_label((*this).gasm as *mut GraphAssembler));
        {
            rt::object!(
                loop_scope =
                    GraphAssemblerLoopScope::<LoopScopeInternal, 1>::construct((*this).gasm as *mut GraphAssembler)
            );
            let loop_header = GraphAssemblerLoopScope::loop_header_label(loop_scope);
            rt::local!(
                GraphAssemblerLabel0,
                loop_body = GraphAssembler::make_label((*this).gasm as *mut GraphAssembler)
            );
            GraphAssembler::goto((*this).gasm as *mut GraphAssembler, loop_header, (*this).initial_value);
            GraphAssembler::bind((*this).gasm as *mut GraphAssembler, loop_header);
            let i = GraphAssemblerLabel::phi_at_as::<Number>(loop_header, 0);
            GraphAssembler::branch_with_hint_node(
                (*this).gasm as *mut GraphAssembler,
                function_3::call_2(&raw const (*this).cond, i).to_node_ptr(),
                loop_body,
                loop_exit,
                BranchHint::True,
            );
            GraphAssembler::bind((*this).gasm as *mut GraphAssembler, loop_body);
            function::call_3(body, i);
            GraphAssembler::goto(
                (*this).gasm as *mut GraphAssembler,
                loop_header,
                function_3::call_2(&raw const (*this).step, i),
            );
        }
        GraphAssembler::bind((*this).gasm as *mut GraphAssembler, loop_exit);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForBuilder1 {
    pub gasm: *mut JSGraphAssembler,
    pub initial_value: TNode<Number>,
    pub cond: function_3<*mut TNode<Number>, TNode<Boolean>>,
    pub step: function_3<*mut TNode<Number>, TNode<Number>>,
    pub body: function_5<__policy_func_117>,
    pub initial_arg0: TNode<Object>,
}

impl ForBuilder1 {
    #[inline]
    pub unsafe fn new(
        gasm: *mut JSGraphAssembler,
        initial_value: TNode<Number>,
        cond: *const function_3<*mut TNode<Number>, TNode<Boolean>>,
        step: *const function_3<*mut TNode<Number>, TNode<Number>>,
        initial_arg0: TNode<Object>,
    ) -> Self {
        Self {
            gasm,
            initial_value,
            cond: function_3::new_copy(cond),
            step: function_3::new_copy(step),
            body: function_5::new(),
            initial_arg0,
        }
    }

    #[inline]
    pub unsafe fn do_(this: *mut Self, body: *const function_5<__policy_func_117>) -> *mut Self {
        function_5::assign(&raw mut (*this).body, body);
        this
    }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> TNode<Object> {
        let mut loop_exit = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_deferred_label_machine_representation(
            &raw mut loop_exit,
            (*this).gasm as *mut GraphAssembler,
            Self::PHI_REPRESENTATION,
        );
        let mut arg0: TNode<Object>;
        {
            rt::object!(
                loop_scope = GraphAssemblerLoopScope::<LoopScopeInternalTagged, 2>::construct(
                    (*this).gasm as *mut GraphAssembler
                )
            );
            let loop_header = GraphAssemblerLoopScope::loop_header_label(loop_scope);
            let mut loop_body = rt::room!(GraphAssemblerLabel<1>);
            GraphAssembler::make_deferred_label_machine_representation(
                &raw mut loop_body,
                (*this).gasm as *mut GraphAssembler,
                Self::PHI_REPRESENTATION,
            );
            GraphAssembler::goto_number(
                (*this).gasm as *mut GraphAssembler,
                loop_header,
                (*this).initial_value,
                (*this).initial_arg0,
            );
            GraphAssembler::bind((*this).gasm as *mut GraphAssembler, loop_header);
            let i = GraphAssemblerLabel::phi_at_as::<Number>(loop_header, 0);
            arg0 = GraphAssemblerLabel::phi_at_as::<Object>(loop_header, 1);
            GraphAssembler::branch_with_hint(
                (*this).gasm as *mut GraphAssembler,
                function_3::call_2(&raw const (*this).cond, i).to_node_ptr(),
                &raw mut loop_body,
                &raw mut loop_exit,
                BranchHint::True,
                arg0,
            );
            GraphAssembler::bind((*this).gasm as *mut GraphAssembler, &raw mut loop_body);
            function_5::call_3(&raw const (*this).body, i, &raw mut arg0);
            GraphAssembler::goto_number(
                (*this).gasm as *mut GraphAssembler,
                loop_header,
                function_3::call_2(&raw const (*this).step, i),
                arg0,
            );
        }
        GraphAssembler::bind((*this).gasm as *mut GraphAssembler, &raw mut loop_exit);
        TNode::unchecked_cast(GraphAssemblerLabel::phi_at_as::<Object>(&raw mut loop_exit, 0).to_node_ptr())
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        reducer: *mut JSCallReducer,
        node: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) {
        (*this).base.base.vptr = rt::table!(JS_CALL_REDUCER_ASSEMBLER_VTABLE);
        {
            let mut t = rt::room!(JSCallReducerAssemblerClosure);
            rt::temp!(t_2, OptionalFnFunction_18);
            JSGraphAssembler::construct(
                this as *mut JSGraphAssembler,
                JSCallReducer::broker(reducer),
                JSCallReducer::js_graph_for_graph_assembler(reducer),
                JSCallReducer::zone_for_graph_assembler(reducer),
                BranchSemantics::JS,
                {
                    OptionalFnFunction_18::construct_from_value_2::<JSCallReducerAssemblerClosure>(t_2.p(), {
                        t = JSCallReducerAssemblerClosure { reducer };
                        &raw mut t
                    });
                    t_2.live()
                },
                Self::MARK_LOOP_EXITS,
            );
        }
        (*this).base.base.vptr = rt::table!(JS_CALL_REDUCER_ASSEMBLER_VTABLE);
        (*this).dependencies = JSCallReducer::dependencies(reducer);
        (*this).node = node;
        GraphAssembler::initialize_effect_control(
            this as *mut GraphAssembler,
            if !effect.is_null() { effect } else { NodeProperties::get_effect_input(node, 0) },
            if !control.is_null() { control } else { NodeProperties::get_control_input(node, 0) },
        );
        // Finish initializing the outermost catch scope.
        let has_handler = NodeProperties::is_exceptional_call(node, &raw mut (*this).base.outermost_handler);
        CatchScope::set_has_handler(&raw mut (*this).base.outermost_catch_scope, has_handler);
    }
}

impl ForBuilder1 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_5::destroy(&raw mut (*this).body);
        function_3::destroy(&raw mut (*this).step);
        function_3::destroy(&raw mut (*this).cond);
    }
}

impl PromiseBuiltinReducerAssembler {
    #[inline]
    pub unsafe fn call_promise_executor(
        this: *mut Self,
        mut executor: TNode<Object>,
        mut resolve: TNode<JSFunction>,
        mut reject: TNode<JSFunction>,
        mut frame_state: FrameState,
    ) {
        let mut n = JSConstructNode::new(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler));
        let p = JSConstructNode::parameters(&raw const n);
        let mut no_feedback_source = FeedbackSource::new();
        let mut no_feedback = JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler).to_node_ptr();
        {
            rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                t.p(),
                CallPromiseExecutorClosure {
                    this_: this,
                    p,
                    no_feedback_source: &raw mut no_feedback_source,
                    executor: &raw mut executor,
                    resolve: &raw mut resolve,
                    reject: &raw mut reject,
                    no_feedback: &raw mut no_feedback,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live());
        }
    }
}

impl PromiseBuiltinReducerAssembler {
    #[inline]
    pub unsafe fn call_promise_reject(
        this: *mut Self,
        mut reject: TNode<JSFunction>,
        mut exception: TNode<Object>,
        mut frame_state: FrameState,
    ) {
        let mut n = JSConstructNode::new(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler));
        let p = JSConstructNode::parameters(&raw const n);
        let mut no_feedback_source = FeedbackSource::new();
        let mut no_feedback = JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler).to_node_ptr();
        {
            rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                t.p(),
                CallPromiseRejectClosure {
                    this_: this,
                    p,
                    no_feedback_source: &raw mut no_feedback_source,
                    reject: &raw mut reject,
                    exception: &raw mut exception,
                    no_feedback: &raw mut no_feedback,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live());
        }
    }
}

impl JSCallReducerAssembler {
    /// Javascript operators.
    pub unsafe fn js_call2(
        this: *mut Self,
        mut function: TNode<Object>,
        mut this_arg: TNode<Object>,
        mut arg0: TNode<Object>,
        mut arg1: TNode<Object>,
        mut frame_state: FrameState,
    ) -> TNode<Object> {
        let mut n = JSCallNode::new(Self::node_ptr(this));
        let p = JSCallNode::parameters(&raw const n);
        {
            rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                t.p(),
                JSCall2Closure {
                    this_: this,
                    p,
                    function: &raw mut function,
                    this_arg: &raw mut this_arg,
                    arg0: &raw mut arg0,
                    arg1: &raw mut arg1,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live())
        }
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn js_call3(
        this: *mut Self,
        mut function: TNode<Object>,
        mut this_arg: TNode<Object>,
        mut arg0: TNode<Object>,
        mut arg1: TNode<Object>,
        mut arg2: TNode<Object>,
        mut frame_state: FrameState,
    ) -> TNode<Object> {
        let mut n = JSCallNode::new(Self::node_ptr(this));
        let p = JSCallNode::parameters(&raw const n);
        {
            rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                t.p(),
                JSCall3Closure {
                    this_: this,
                    p,
                    function: &raw mut function,
                    this_arg: &raw mut this_arg,
                    arg0: &raw mut arg0,
                    arg1: &raw mut arg1,
                    arg2: &raw mut arg2,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live())
        }
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn js_call4(
        this: *mut Self,
        mut function: TNode<Object>,
        mut this_arg: TNode<Object>,
        mut arg0: TNode<Object>,
        mut arg1: TNode<Object>,
        mut arg2: TNode<Object>,
        mut arg3: TNode<Object>,
        mut frame_state: FrameState,
    ) -> TNode<Object> {
        let mut n = JSCallNode::new(Self::node_ptr(this));
        let p = JSCallNode::parameters(&raw const n);
        {
            rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                t.p(),
                JSCall4Closure {
                    this_: this,
                    p,
                    function: &raw mut function,
                    this_arg: &raw mut this_arg,
                    arg0: &raw mut arg0,
                    arg1: &raw mut arg1,
                    arg2: &raw mut arg2,
                    arg3: &raw mut arg3,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live())
        }
    }
}

impl JSCallReducerAssembler {
    /// Emplace a copy of the call node into the graph at current effect/control.
    pub unsafe fn copy_node(this: *mut Self) -> TNode<Object> {
        rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
            t.p(),
            CopyNodeClosure { this_: this },
        );
        JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live())
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_substring(this: *mut Self) -> TNode<String> {
        let receiver = Self::receiver_input(this);
        let start = Self::argument(this, 0);
        let mut end = Self::argument_or_undefined(this, 1);
        let receiver_string = Self::check_string(this, receiver);
        let start_smi = TNode::<Number>::from_t_node_smi(Self::check_smi(this, start));
        let mut length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        let end_smi: TNode<Number> = {
            rt::temp!(t, IfBuilder1<Number, Boolean>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
            JSGraphAssembler::select_if::<Number>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::is_undefined(this as *mut JSGraphAssembler, end),
            );
            IfBuilder1::<Number, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                IfBuilder1::expect_false(IfBuilder1::else_(
                    IfBuilder1::<Number, Boolean>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSubstringClosure { length: &raw mut length },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2 {
                                this_: this,
                                end: &raw mut end,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        };
        let zero = TNode::<Number>::unchecked_cast(
            JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler).to_node_ptr(),
        );
        let final_start = JSGraphAssembler::number_min(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::number_max(this as *mut JSGraphAssembler, start_smi, zero),
            length,
        );
        let final_end = JSGraphAssembler::number_min(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::number_max(this as *mut JSGraphAssembler, end_smi, zero),
            length,
        );
        let from = JSGraphAssembler::number_min(this as *mut JSGraphAssembler, final_start, final_end);
        let to = JSGraphAssembler::number_max(this as *mut JSGraphAssembler, final_start, final_end);
        JSGraphAssembler::string_substring(this as *mut JSGraphAssembler, receiver_string, from, to)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_starts_with(this: *mut Self) -> TNode<Boolean> {
        let receiver = Self::receiver_input(this);
        let search_element = Self::argument_or_undefined(this, 0);
        let start = Self::argument_or_zero_if_undefined(this, 1);
        let mut receiver_string = Self::check_string(this, receiver);
        let mut search_string = Self::check_string(this, search_element);
        let start_smi = Self::check_smi(this, start);
        let length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        let zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let mut clamped_start = JSGraphAssembler::number_min(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::number_max(this as *mut JSGraphAssembler, TNode::from_t_node_smi(start_smi), zero),
            length,
        );
        let search_string_length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, search_string);
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_with_rep(&raw mut out, this as *mut GraphAssembler, MachineRepresentation::Tagged);
        let search_string_too_long = JSGraphAssembler::number_less_than(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::number_subtract(this as *mut JSGraphAssembler, length, clamped_start),
            search_string_length,
        );
        GraphAssembler::goto_if_with_hint(
            this as *mut GraphAssembler,
            search_string_too_long.to_node_ptr(),
            &raw mut out,
            BranchHint::False,
            JSGraphAssembler::false_constant(this as *mut JSGraphAssembler),
        );
        const { assert!(String::MAX_LENGTH <= SMI_MAX_VALUE as u32) };
        {
            rt::temp!(t, ForBuilder0);
            rt::temp!(t_2, function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>);
            Self::for_zero_until(t.p(), this, search_string_length);
            ForBuilder0::do_(t.live(), {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>::construct(
                    t_2.p(),
                    ReduceStringPrototypeStartsWithClosure {
                        this_: this,
                        clamped_start: &raw mut clamped_start,
                        receiver_string: &raw mut receiver_string,
                        search_string: &raw mut search_string,
                        out: &raw mut out,
                    },
                );
                t_2.live()
            });
        }
        GraphAssembler::goto(
            this as *mut GraphAssembler,
            &raw mut out,
            JSGraphAssembler::true_constant(this as *mut JSGraphAssembler),
        );
        GraphAssembler::bind(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel::phi_at_as(&raw mut out, 0)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_ends_with_with_search_element_string(
        this: *mut Self,
        search_element_string: StringRef,
    ) -> TNode<Boolean> {
        let receiver = Self::receiver_input(this);
        let mut end_position = Self::argument_or_undefined(this, 1);
        let mut zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let receiver_string = Self::check_string(this, receiver);
        let mut length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        let search_string_length = StringRef::length(&raw const search_element_string) as i32;
        let clamped_end: TNode<Number> = {
            rt::temp!(t, IfBuilder1<Number, Boolean>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
            JSGraphAssembler::select_if::<Number>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::is_undefined(this as *mut JSGraphAssembler, end_position),
            );
            IfBuilder1::<Number, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                IfBuilder1::expect_true(IfBuilder1::else_(
                    IfBuilder1::<Number, Boolean>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4 { length: &raw mut length },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure {
                                this_: this,
                                end_position: &raw mut end_position,
                                zero: &raw mut zero,
                                length: &raw mut length,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        };
        let start = JSGraphAssembler::number_subtract(
            this as *mut JSGraphAssembler,
            clamped_end,
            JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, search_string_length as f64),
        );
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_with_rep(&raw mut out, this as *mut GraphAssembler, MachineRepresentation::Tagged);
        let search_string_too_long = JSGraphAssembler::number_less_than(this as *mut JSGraphAssembler, start, zero);
        GraphAssembler::goto_if_with_hint(
            this as *mut GraphAssembler,
            search_string_too_long.to_node_ptr(),
            &raw mut out,
            BranchHint::False,
            JSGraphAssembler::false_constant(this as *mut JSGraphAssembler),
        );
        for i in 0..search_string_length {
            let k = JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, i as f64);
            let receiver_string_position = TNode::<Number>::unchecked_cast(
                GraphAssembler::type_guard(
                    this as *mut GraphAssembler,
                    Type::unsigned_small(),
                    JSGraphAssembler::number_add(this as *mut JSGraphAssembler, k, start),
                )
                .to_node_ptr(),
            );
            let receiver_string_char = JSGraphAssembler::string_char_code_at(
                this as *mut JSGraphAssembler,
                receiver_string,
                receiver_string_position,
            );
            let search_string_char = JSGraph::constant_no_hole(
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                *optional::value_move(&mut StringRef::get_char(
                    &raw const search_element_string,
                    JSGraphAssembler::broker(this as *const JSGraphAssembler),
                    i as u32,
                )) as f64,
            );
            let is_equal = TFGraph::new_node_with_2_nodes(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_equal(JSGraphAssembler::simplified(this as *mut JSGraphAssembler)),
                receiver_string_char,
                search_string_char,
            );
            GraphAssembler::goto_if_not(
                this as *mut GraphAssembler,
                is_equal,
                &raw mut out,
                JSGraphAssembler::false_constant(this as *mut JSGraphAssembler),
            );
        }
        GraphAssembler::goto(
            this as *mut GraphAssembler,
            &raw mut out,
            JSGraphAssembler::true_constant(this as *mut JSGraphAssembler),
        );
        GraphAssembler::bind(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel::phi_at_as(&raw mut out, 0)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_ends_with(this: *mut Self) -> TNode<Boolean> {
        let receiver = Self::receiver_input(this);
        let search_string = Self::argument_or_undefined(this, 0);
        let mut end_position = Self::argument_or_undefined(this, 1);
        let mut zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let mut receiver_string = Self::check_string(this, receiver);
        let mut length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        let mut search_element_string = Self::check_string(this, search_string);
        let search_string_length =
            JSGraphAssembler::string_length(this as *mut JSGraphAssembler, search_element_string);
        let clamped_end: TNode<Number> = {
            rt::temp!(t, IfBuilder1<Number, Boolean>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
            JSGraphAssembler::select_if::<Number>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::is_undefined(this as *mut JSGraphAssembler, end_position),
            );
            IfBuilder1::<Number, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                IfBuilder1::expect_true(IfBuilder1::else_(
                    IfBuilder1::<Number, Boolean>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5 { length: &raw mut length },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2 {
                                this_: this,
                                end_position: &raw mut end_position,
                                zero: &raw mut zero,
                                length: &raw mut length,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        };
        let mut start =
            JSGraphAssembler::number_subtract(this as *mut JSGraphAssembler, clamped_end, search_string_length);
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_with_rep(&raw mut out, this as *mut GraphAssembler, MachineRepresentation::Tagged);
        let search_string_too_long = JSGraphAssembler::number_less_than(this as *mut JSGraphAssembler, start, zero);
        GraphAssembler::goto_if_with_hint(
            this as *mut GraphAssembler,
            search_string_too_long.to_node_ptr(),
            &raw mut out,
            BranchHint::False,
            JSGraphAssembler::false_constant(this as *mut JSGraphAssembler),
        );
        {
            rt::temp!(t, ForBuilder0);
            rt::temp!(t_2, function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>);
            Self::for_zero_until(t.p(), this, search_string_length);
            ForBuilder0::do_(t.live(), {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>::construct(
                    t_2.p(),
                    JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3 {
                        this_: this,
                        start: &raw mut start,
                        receiver_string: &raw mut receiver_string,
                        search_element_string: &raw mut search_element_string,
                        out: &raw mut out,
                    },
                );
                t_2.live()
            });
        }
        GraphAssembler::goto(
            this as *mut GraphAssembler,
            &raw mut out,
            JSGraphAssembler::true_constant(this as *mut JSGraphAssembler),
        );
        GraphAssembler::bind(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel::phi_at_as(&raw mut out, 0)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_char_at(this: *mut Self, speculation_mode: SpeculationMode) -> TNode<String> {
        let receiver = Self::receiver_input(this);
        let index = Self::argument_or_zero_if_undefined(this, 0);
        let mut receiver_string = Self::check_string(this, receiver);
        let mut length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        if matches!(speculation_mode, SpeculationMode::DisallowBoundsCheckSpeculation) {
            let mut index_smi = TNode::<Number>::from_t_node_smi(Self::check_smi(this, index));
            return {
                rt::temp!(t, IfBuilder1<String, Boolean>);
                rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>);
                rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>);
                JSGraphAssembler::select_if::<String>(
                    t.p(),
                    this as *mut JSGraphAssembler,
                    JSGraphAssembler::number_less_than(
                        this as *mut JSGraphAssembler,
                        index_smi,
                        JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                    ),
                );
                IfBuilder1::<String, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
                    IfBuilder1::expect_false(IfBuilder1::else_(
                        IfBuilder1::<String, Boolean>::then(t.live(), {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>::construct(
                                t_2.p(),
                                JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3 { this_: this },
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>::construct(
                                t_3.p(),
                                JSCallReducerAssemblerReduceStringPrototypeCharAtClosure {
                                    this_: this,
                                    index_smi: &raw mut index_smi,
                                    length: &raw mut length,
                                    receiver_string: &raw mut receiver_string,
                                },
                            );
                            t_3.live()
                        },
                    )),
                )
            };
        }
        let bounded_index = Self::check_bounds(this, index, length, BytecodeGraphBuilderFlags::new());
        JSGraphAssembler::string_from_single_char_code(
            this as *mut JSGraphAssembler,
            TNode::unchecked_cast(JSGraphAssembler::string_char_code_at(
                this as *mut JSGraphAssembler,
                receiver_string,
                bounded_index,
            )),
        )
    }
}

impl JSCallReducerAssemblerReduceStringPrototypeCharAtClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String> {
        rt::temp!(t, IfBuilder1<String, Boolean>);
        rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>);
        rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>);
        JSGraphAssembler::select_if::<String>(
            t.p(),
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::number_less_than(
                (*this).this_ as *mut JSGraphAssembler,
                *(*this).index_smi,
                *(*this).length,
            ),
        );
        IfBuilder1::<String, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(IfBuilder1::expect_true(
            IfBuilder1::else_(
                IfBuilder1::<String, Boolean>::then(t.live(), {
                    function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>::construct(
                        t_2.p(),
                        JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2 {
                            this_: (*this).this_,
                            receiver_string: (*this).receiver_string,
                            index_smi: (*this).index_smi,
                        },
                    );
                    t_2.live()
                }),
                {
                    function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>::construct(
                        t_3.p(),
                        JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4 { this_: (*this).this_ },
                    );
                    t_3.live()
                },
            ),
        ))
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_char_code_at(
        this: *mut Self,
        speculation_mode: SpeculationMode,
    ) -> TNode<Number> {
        let receiver = Self::receiver_input(this);
        let index = Self::argument_or_zero_if_undefined(this, 0);
        let mut receiver_string = Self::check_string(this, receiver);
        let mut length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        if matches!(speculation_mode, SpeculationMode::DisallowBoundsCheckSpeculation) {
            let mut index_smi = TNode::<Number>::from_t_node_smi(Self::check_smi(this, index));
            return {
                rt::temp!(t, IfBuilder1<Number, Boolean>);
                rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
                rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
                JSGraphAssembler::select_if::<Number>(
                    t.p(),
                    this as *mut JSGraphAssembler,
                    JSGraphAssembler::number_less_than(
                        this as *mut JSGraphAssembler,
                        index_smi,
                        JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                    ),
                );
                IfBuilder1::<Number, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                    IfBuilder1::expect_false(IfBuilder1::else_(
                        IfBuilder1::<Number, Boolean>::then(t.live(), {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                                t_2.p(),
                                JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3 { this_: this },
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                                t_3.p(),
                                JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure {
                                    this_: this,
                                    index_smi: &raw mut index_smi,
                                    length: &raw mut length,
                                    receiver_string: &raw mut receiver_string,
                                },
                            );
                            t_3.live()
                        },
                    )),
                )
            };
        }
        let bounded_index = Self::check_bounds(this, index, length, BytecodeGraphBuilderFlags::new());
        TNode::unchecked_cast(JSGraphAssembler::string_char_code_at(
            this as *mut JSGraphAssembler,
            receiver_string,
            bounded_index,
        ))
    }
}

impl JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Number> {
        rt::temp!(t, IfBuilder1<Number, Boolean>);
        rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
        rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
        JSGraphAssembler::select_if::<Number>(
            t.p(),
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::number_less_than(
                (*this).this_ as *mut JSGraphAssembler,
                *(*this).index_smi,
                *(*this).length,
            ),
        );
        IfBuilder1::<Number, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(IfBuilder1::expect_true(
            IfBuilder1::else_(
                IfBuilder1::<Number, Boolean>::then(t.live(), {
                    function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                        t_2.p(),
                        JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2 {
                            this_: (*this).this_,
                            receiver_string: (*this).receiver_string,
                            index_smi: (*this).index_smi,
                        },
                    );
                    t_2.live()
                }),
                {
                    function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                        t_3.p(),
                        JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4 { this_: (*this).this_ },
                    );
                    t_3.live()
                },
            ),
        ))
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_slice(this: *mut Self) -> TNode<String> {
        let receiver = Self::receiver_input(this);
        let mut receiver_string = Self::check_string(this, receiver);
        let mut length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        let start = Self::argument(this, 0);
        let mut end = Self::argument_or_undefined(this, 1);
        // Special case str.slice(-1) to str.charAt(str.length - 1).
        // This will not hit if the start offset is not known to be the -1 constant
        // during this reduction, nor if the end argument is explicitly rather than
        // implicitly undefined; hopefully in common cases the code will explicitly
        // use the -1 literal.
        if Self::argument_count(this) == 1 {
            let mut m = NumberMatcher::new(start.to_node_ptr());
            if NumberMatcher::is(&raw const m, &-1.0) {
                return {
                    rt::temp!(t, IfBuilder1<String, Boolean>);
                    rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>);
                    rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>);
                    JSGraphAssembler::select_if::<String>(
                        t.p(),
                        this as *mut JSGraphAssembler,
                        JSGraphAssembler::reference_equal(
                            this as *mut JSGraphAssembler,
                            TNode::from_t_node_string(receiver_string),
                            TNode::from_t_node_string(JSGraphAssembler::empty_string_constant(
                                this as *mut JSGraphAssembler,
                            )),
                        ),
                    );
                    IfBuilder1::<String, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
                        IfBuilder1::else_(
                            IfBuilder1::<String, Boolean>::then(t.live(), {
                                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>::construct(t_2.p(), JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7 { this_: this });
                                t_2.live()
                            }),
                            {
                                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>::construct(t_3.p(), JSCallReducerAssemblerReduceStringPrototypeSliceClosure { this_: this, receiver_string: &raw mut receiver_string, length: &raw mut length, m: &raw mut m });
                                t_3.live()
                            },
                        ),
                    )
                };
            }
        }
        let mut start_smi = TNode::<Number>::from_t_node_smi(Self::check_smi(this, start));
        let mut end_smi: TNode<Number> = {
            rt::temp!(t, IfBuilder1<Number, Boolean>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
            JSGraphAssembler::select_if::<Number>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::is_undefined(this as *mut JSGraphAssembler, end),
            );
            IfBuilder1::<Number, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                IfBuilder1::expect_false(IfBuilder1::else_(
                    IfBuilder1::<Number, Boolean>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8 { length: &raw mut length },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10 {
                                this_: this,
                                end: &raw mut end,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        };
        let mut zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let from_untyped: TNode<Number> = {
            rt::temp!(t, IfBuilder1<Number, Boolean>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
            JSGraphAssembler::select_if::<Number>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::number_less_than(this as *mut JSGraphAssembler, start_smi, zero),
            );
            IfBuilder1::<Number, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                IfBuilder1::expect_false(IfBuilder1::else_(
                    IfBuilder1::<Number, Boolean>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2 {
                                this_: this,
                                length: &raw mut length,
                                start_smi: &raw mut start_smi,
                                zero: &raw mut zero,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3 {
                                this_: this,
                                start_smi: &raw mut start_smi,
                                length: &raw mut length,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        };
        // {from} is always in non-negative Smi range, but our typer cannot figure
        // that out yet.
        let mut from = Self::type_guard_unsigned_small(this, TNode::from_t_node_number(from_untyped));
        let to_untyped: TNode<Number> = {
            rt::temp!(t, IfBuilder1<Number, Boolean>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
            JSGraphAssembler::select_if::<Number>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::number_less_than(this as *mut JSGraphAssembler, end_smi, zero),
            );
            IfBuilder1::<Number, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                IfBuilder1::expect_false(IfBuilder1::else_(
                    IfBuilder1::<Number, Boolean>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4 {
                                this_: this,
                                length: &raw mut length,
                                end_smi: &raw mut end_smi,
                                zero: &raw mut zero,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5 {
                                this_: this,
                                end_smi: &raw mut end_smi,
                                length: &raw mut length,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        };
        // {to} is always in non-negative Smi range, but our typer cannot figure that
        // out yet.
        let mut to = Self::type_guard_unsigned_small(this, TNode::from_t_node_number(to_untyped));
        {
            rt::temp!(t, IfBuilder1<String, Boolean>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>);
            JSGraphAssembler::select_if::<String>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::number_less_than(
                    this as *mut JSGraphAssembler,
                    TNode::from_t_node_smi(from),
                    TNode::from_t_node_smi(to),
                ),
            );
            IfBuilder1::<String, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
                IfBuilder1::expect_true(IfBuilder1::else_(
                    IfBuilder1::<String, Boolean>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>::construct(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6 {
                                this_: this,
                                receiver_string: &raw mut receiver_string,
                                from: &raw mut from,
                                to: &raw mut to,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>::construct(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9 { this_: this },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_at(
        this: *mut Self,
        maps: *mut ZoneVector<MapRef>,
        needs_fallback_builtin_call: bool,
    ) -> TNode<Object> {
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut index = JSCallReducerAssembler::argument_or_zero_if_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut index_num = TNode::<Number>::from_t_node_smi(JSCallReducerAssembler::check_smi(
            this as *mut JSCallReducerAssembler,
            index,
        ));
        let elements = Self::load_elements(this, TNode::from_t_node_js_array(receiver));
        let receiver_map = TNode::<Map>::unchecked_cast(JSGraphAssembler::load_field_node(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            receiver.to_node_ptr(),
        ));
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_with_rep(&raw mut out, this as *mut GraphAssembler, MachineRepresentation::Tagged);
        for map in rt::values(ZoneVector::begin_mut(maps), ZoneVector::end_mut(maps)) {
            rt::local!(
                GraphAssemblerLabel0,
                correct_map_label = GraphAssembler::make_label(this as *mut GraphAssembler)
            );
            rt::local!(GraphAssemblerLabel0, wrong_map_label = GraphAssembler::make_label(this as *mut GraphAssembler));
            let is_map_equal = JSGraphAssembler::reference_equal(
                this as *mut JSGraphAssembler,
                TNode::from_t_node_map(receiver_map),
                JSGraphAssembler::constant(this as *mut JSGraphAssembler, map.base.base),
            );
            GraphAssembler::branch(
                this as *mut GraphAssembler,
                is_map_equal.to_node_ptr(),
                correct_map_label,
                wrong_map_label,
            );
            GraphAssembler::bind(this as *mut GraphAssembler, correct_map_label);
            let mut length = TNode::<Number>::from_t_node_smi(Self::load_js_array_length(
                this,
                receiver,
                MapRef::elements_kind(&raw const map),
            ));
            // If index is less than 0, then subtract from length.
            let cond = JSGraphAssembler::number_less_than(
                this as *mut JSGraphAssembler,
                index_num,
                JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
            );
            // Most common usage should be .at(-1)
            let mut real_index_num: TNode<Number> = {
                rt::temp!(t, IfBuilder1<Number, Boolean>);
                rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
                rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
                JSGraphAssembler::select_if::<Number>(t.p(), this as *mut JSGraphAssembler, cond);
                IfBuilder1::<Number, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                    IfBuilder1::expect_true(IfBuilder1::else_(
                        IfBuilder1::<Number, Boolean>::then(t.live(), {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                                t_2.p(),
                                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure {
                                    this_: this,
                                    length: &raw mut length,
                                    index_num: &raw mut index_num,
                                },
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                                t_3.p(),
                                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3 {
                                    index_num: &raw mut index_num,
                                },
                            );
                            t_3.live()
                        },
                    )),
                )
            };
            // Bound checking.
            GraphAssembler::goto_if(
                this as *mut GraphAssembler,
                JSGraphAssembler::number_less_than(
                    this as *mut JSGraphAssembler,
                    real_index_num,
                    JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                )
                .to_node_ptr(),
                &raw mut out,
                JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler),
            );
            GraphAssembler::goto_if_not(
                this as *mut GraphAssembler,
                JSGraphAssembler::number_less_than(this as *mut JSGraphAssembler, real_index_num, length).to_node_ptr(),
                &raw mut out,
                JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler),
            );
            if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                real_index_num = JSCallReducerAssembler::check_bounds(
                    this as *mut JSCallReducerAssembler,
                    TNode::from_t_node_number(real_index_num),
                    length,
                    BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
                );
            }
            // Retrieving element at index.
            let mut element = JSGraphAssembler::load_element(
                this as *mut JSGraphAssembler,
                &AccessBuilder::for_fixed_array_element_with_kind(MapRef::elements_kind(&raw const map)),
                TNode::from_t_node_fixed_array_base(elements),
                real_index_num,
            );
            if is_holey_elements_kind(MapRef::elements_kind(&raw const map)) {
                // This case is needed in particular for HOLEY_DOUBLE_ELEMENTS: raw
                // doubles are stored in the FixedDoubleArray, and need to be converted to
                // HeapNumber or to Smi so that this function can return an Object. The
                // automatic converstion performed by
                // RepresentationChanger::get_tagged_representation_for does not handle
                // holes, so we convert manually a potential hole here.
                element = JSCallReducerAssembler::convert_hole_to_undefined(
                    this as *mut JSCallReducerAssembler,
                    element,
                    MapRef::elements_kind(&raw const map),
                );
            }
            GraphAssembler::goto(this as *mut GraphAssembler, &raw mut out, element);
            GraphAssembler::bind(this as *mut GraphAssembler, wrong_map_label);
        }
        if needs_fallback_builtin_call {
            let mut n = JSCallNode::new(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler));
            let p = JSCallNode::parameters(&raw const n);
            // We set SpeculationMode to DisallowSpeculation to avoid infinite
            // recursion on the node we're creating (since, after all, it's calling
            // Array.Prototype.at).
            let mut op = JSOperatorBuilder::call(
                JSGraphAssembler::javascript(this as *const JSGraphAssembler),
                JSCallOrConstructNode::arity_for_argc(1) as usize,
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                ConvertReceiverMode::NotNullOrUndefined,
                SpeculationMode::DisallowSpeculation,
                CallFeedbackRelation::Target,
            );
            let mut fallback_builtin =
                Node::input_at(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler), 0);
            let res: TNode<Object> = {
                rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                    t.p(),
                    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2 {
                        this_: this,
                        op: &raw mut op,
                        fallback_builtin: &raw mut fallback_builtin,
                        receiver: &raw mut receiver,
                        index: &raw mut index,
                        n: &raw mut n,
                    },
                );
                JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live())
            };
            GraphAssembler::goto(this as *mut GraphAssembler, &raw mut out, res);
        } else {
            GraphAssembler::goto(
                this as *mut GraphAssembler,
                &raw mut out,
                JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler),
            );
        }
        GraphAssembler::bind(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel::phi_at_as(&raw mut out, 0)
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_for_each(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
    ) -> TNode<Object> {
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 1);
        let original_length = TNode::<Number>::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        let mut frame_state_params = ForEachFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            original_length: TNode::from_t_node_number(original_length),
        };
        JSCallReducerAssembler::throw_if_not_callable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            for_each_loop_lazy_frame_state(
                &raw const frame_state_params,
                TNode::from_t_node_number(JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler)),
            ),
        );
        {
            rt::temp!(t, ForBuilder0);
            rt::temp!(t_2, function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>);
            JSCallReducerAssembler::for_zero_until(t.p(), this as *mut JSCallReducerAssembler, original_length);
            ForBuilder0::do_(t.live(), {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>::construct(
                    t_2.p(),
                    ReduceArrayPrototypeForEachClosure {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        receiver: &raw mut receiver,
                        fncallback: &raw mut fncallback,
                        this_arg: &raw mut this_arg,
                    },
                );
                t_2.live()
            });
        }
        TNode::from_t_node_undefined(JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler))
    }
}

impl ReduceArrayPrototypeForEachClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode<Number>) {
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            for_each_loop_eager_frame_state((*this).frame_state_params, TNode::from_t_node_number(k)),
        );
        // Deopt if the map has changed during the iteration.
        JSCallReducerAssembler::maybe_insert_map_checks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleNumber::assign_pair(&mut tie_with_2_args::<_, _, TupleNumber>(&raw mut k, &raw mut element), &raw mut t);
        rt::local!(
            GraphAssemblerLabel0,
            continue_label = GraphAssembler::make_label((*this).this_ as *mut GraphAssembler)
        );
        element = IteratingArrayBuiltinReducerAssembler::maybe_skip_hole_object(
            (*this).this_,
            element,
            *(*this).kind,
            continue_label,
        );
        let next_k = JSGraphAssembler::number_add(
            (*this).this_ as *mut JSGraphAssembler,
            k,
            JSGraphAssembler::one_constant((*this).this_ as *mut JSGraphAssembler),
        );
        JSCallReducerAssembler::js_call3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::from_t_node_number(k),
            TNode::from_t_node_js_array(*(*this).receiver),
            for_each_loop_lazy_frame_state((*this).frame_state_params, TNode::from_t_node_number(next_k)),
        );
        GraphAssembler::goto_graph_assembler_label((*this).this_ as *mut GraphAssembler, continue_label);
        GraphAssembler::bind((*this).this_ as *mut GraphAssembler, continue_label);
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_sort(
        this: *mut Self,
        inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
    ) -> TNode<Object> {
        // Inline a small insertion sort directly into the Turbofan graph.
        //
        // Fast path (length <= MAX_INLINE_SORT_LENGTH):
        //   1. Copy receiver's elements into a temporary FixedArray (the spec's
        //      _items_ snapshot per ECMA-262 23.1.3.30).
        //   2. Insertion-sort the temp array, calling comparefn for each
        //      comparison.  After each shift, restore the pivot to temp_array[j]
        //      so that the array remains a valid permutation of the original
        //      elements at every cmp call boundary.
        //   3. Copy sorted elements back into the receiver.
        //
        // Slow path (length > MAX_INLINE_SORT_LENGTH):
        //   Call Array.prototype.sort with DisallowSpeculation to prevent
        //   re-reduction.
        //
        // On any deopt the ArraySortContinueFromSnapshot{Eager,Lazy}DeoptContinuation
        // builtins hand temp_array + the original length to the generic PowerSort
        // tail.  This preserves the spec's snapshot semantics across deopts:
        // comparefn side effects on the receiver are overwritten by the writeback
        // and never leak into the final result.
        let mut outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut comparefn = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut original_length = TNode::<Number>::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        // Branch: fast path vs slow path.
        rt::local!(GraphAssemblerLabel0, slow_label = GraphAssembler::make_deferred_label(this as *mut GraphAssembler));
        rt::local!(GraphAssemblerLabel0, done_label = GraphAssembler::make_label(this as *mut GraphAssembler));
        // length > MAX_INLINE_SORT_SIZE -> slow path.
        GraphAssembler::goto_if_2(
            this as *mut GraphAssembler,
            JSGraphAssembler::number_less_than(
                this as *mut JSGraphAssembler,
                JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, MAX_INLINE_SORT_SIZE as f64),
                original_length,
            )
            .to_node_ptr(),
            slow_label,
        );
        if FlagValues::TURBO_TYPER_HARDENING.to_value() {
            original_length = JSCallReducerAssembler::check_bounds(
                this as *mut JSCallReducerAssembler,
                TNode::from_t_node_number(original_length),
                JSGraphAssembler::number_constant(
                    this as *mut JSGraphAssembler,
                    (JSArray::MAX_INLINE_SORT_LENGTH + 1) as f64,
                ),
                BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
            );
        }
        // Fast path: inline insertion sort on a temporary FixedArray.
        {
            // Allocate a temporary FixedArray of MAX_INLINE_SORT_SIZE.  We always
            // allocate the max size so that the allocation is constant-sized.
            let fixed_array_map =
                JSHeapBroker::fixed_array_map(JSGraphAssembler::broker(this as *const JSGraphAssembler));
            let mut ab = AllocationBuilder::new(
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
                GraphAssembler::effect(this as *const GraphAssembler).base.to_node_ptr(),
                GraphAssembler::control(this as *const GraphAssembler).base.to_node_ptr(),
            );
            check!(
                AllocationBuilder::can_allocate_array(
                    &raw mut ab,
                    MAX_INLINE_SORT_SIZE,
                    fixed_array_map,
                    AllocationType::Young
                ),
                c"ab.CanAllocateArray(kMaxInlineSortSize, fixed_array_map)"
            );
            AllocationBuilder::allocate_array(
                &raw mut ab,
                MAX_INLINE_SORT_SIZE,
                fixed_array_map,
                AllocationType::Young,
            );
            for k in 0..MAX_INLINE_SORT_SIZE {
                AllocationBuilder::store(
                    &raw mut ab,
                    &AccessBuilder::for_fixed_array_slot(k as usize, WriteBarrierKind::FullWriteBarrier),
                    JSGraph::zero_constant(JSGraphAssembler::jsgraph(this as *const JSGraphAssembler)).to_node_ptr(),
                );
            }
            let mut temp_array = TNode::<FixedArray>::unchecked_cast(AllocationBuilder::finish(&raw mut ab));
            GraphAssembler::initialize_effect_control(
                this as *mut GraphAssembler,
                temp_array.to_node_ptr(),
                GraphAssembler::control(this as *const GraphAssembler).base.to_node_ptr(),
            );
            // Deopt frame state params: temp_array (the snapshot) and original_length
            // are threaded through every continuation point so the continuation
            // builtin can hand the snapshot to the generic PowerSort tail.
            let frame_state_params = SortFrameStateParams {
                jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                shared,
                context,
                target,
                outer_frame_state,
                receiver: TNode::from_t_node_js_array(receiver),
                comparefn,
                temp_array: TNode::from_t_node_fixed_array(temp_array),
                original_length: TNode::from_t_node_number(original_length),
            };
            // Copy-in: temp_array[k] = elements[k] for k in [0, length).
            // No CheckBounds needed: k in [0, length) and the receiver's length is
            // original_length (no callbacks have run yet).
            let mut element_access = AccessBuilder::for_fixed_array_element_with_kind(kind);
            let mut elements = Self::load_elements(this, TNode::from_t_node_js_array(receiver));
            // For PACKED_ELEMENTS the receiver may contain Undefined values, which
            // CompareArrayElements (ECMA-262 23.1.3.30) special-cases by sorting to
            // the end without invoking the comparator -- semantics the inlined
            // insertion sort cannot implement.  Deopt during the copy-in if we see
            // any; the deopt resumes at the .sort call site and the generic builtin
            // (which compacts Undefineds before sorting) handles it correctly.
            // PACKED_SMI_ELEMENTS cannot hold Undefined, so the check is omitted.
            let check_undefined = !is_smi_elements_kind(kind);
            {
                rt::temp!(t, ForBuilder0);
                rt::temp!(t_2, function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>);
                JSCallReducerAssembler::for_zero_until(t.p(), this as *mut JSCallReducerAssembler, original_length);
                ForBuilder0::do_(t.live(), {
                    function::<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>::construct(
                        t_2.p(),
                        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2 {
                            this_: this,
                            element_access: &raw mut element_access,
                            elements: &raw mut elements,
                            check_undefined: &raw const check_undefined,
                            temp_array: &raw mut temp_array,
                        },
                    );
                    t_2.live()
                });
            }
            // Outer loop: for (i = 1; i < length; i++).
            rt::local!(GraphAssemblerLabel0, outer_exit = GraphAssembler::make_label(this as *mut GraphAssembler));
            {
                rt::object!(
                    outer_scope =
                        GraphAssemblerLoopScope::<LoopScopeInternal, 1>::construct(this as *mut GraphAssembler)
                );
                let outer_header = GraphAssemblerLoopScope::loop_header_label(outer_scope);
                rt::local!(GraphAssemblerLabel0, outer_body = GraphAssembler::make_label(this as *mut GraphAssembler));
                GraphAssembler::goto(
                    this as *mut GraphAssembler,
                    outer_header,
                    JSGraphAssembler::one_constant(this as *mut JSGraphAssembler),
                );
                GraphAssembler::bind(this as *mut GraphAssembler, outer_header);
                let mut i = GraphAssemblerLabel::phi_at_as::<Number>(outer_header, 0);
                if !V8_FLAGS.turbo_loop_variable.to_value() {
                    // Without loop variable analysis, Turbofan's typer is unable to
                    // derive a sufficiently precise type here. This is not a soundness
                    // problem, but triggers graph verification errors. So we only
                    // insert the type_guard if necessary.
                    i = TNode::<Number>::unchecked_cast(
                        GraphAssembler::type_guard(this as *mut GraphAssembler, Type::unsigned_small(), i)
                            .to_node_ptr(),
                    );
                }
                GraphAssembler::branch_with_hint_node(
                    this as *mut GraphAssembler,
                    JSGraphAssembler::number_less_than(this as *mut JSGraphAssembler, i, original_length).to_node_ptr(),
                    outer_body,
                    outer_exit,
                    BranchHint::None,
                );
                GraphAssembler::bind(this as *mut GraphAssembler, outer_body);
                // Load pivot = temp_array[i].
                let pivot = JSGraphAssembler::load_element(
                    this as *mut JSGraphAssembler,
                    &raw const element_access,
                    TNode::from_t_node_fixed_array(temp_array),
                    i,
                );
                // Inner loop: j = i-1 downto 0.
                rt::local!(
                    GraphAssemblerLabel0,
                    inner_exit = GraphAssembler::make_deferred_label(this as *mut GraphAssembler)
                );
                {
                    rt::object!(
                        inner_scope =
                            GraphAssemblerLoopScope::<LoopScopeInternal, 1>::construct(this as *mut GraphAssembler)
                    );
                    let inner_header = GraphAssemblerLoopScope::loop_header_label(inner_scope);
                    let j_init = JSGraphAssembler::number_add(
                        this as *mut JSGraphAssembler,
                        i,
                        JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, -1.0),
                    );
                    GraphAssembler::goto(this as *mut GraphAssembler, inner_header, j_init);
                    GraphAssembler::bind(this as *mut GraphAssembler, inner_header);
                    let mut j = GraphAssemblerLabel::phi_at_as::<Number>(inner_header, 0);
                    if !V8_FLAGS.turbo_loop_variable.to_value() {
                        // Without loop variable analysis, Turbofan's typer is unable to
                        // derive a sufficiently precise type here. This is not a
                        // soundness problem, but triggers graph verification errors. So
                        // we only insert the type_guard if necessary.  signed_small (not
                        // unsigned_small) because j can be -1 transiently before the
                        // j < 0 exit below.
                        j = TNode::<Number>::unchecked_cast(
                            GraphAssembler::type_guard(this as *mut GraphAssembler, Type::signed_small(), j)
                                .to_node_ptr(),
                        );
                    }
                    // Exit when j < 0 (pivot belongs at index 0).
                    GraphAssembler::goto_if_with_hint_branch_hint(
                        this as *mut GraphAssembler,
                        JSGraphAssembler::number_less_than(
                            this as *mut JSGraphAssembler,
                            j,
                            JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                        )
                        .to_node_ptr(),
                        inner_exit,
                        BranchHint::None,
                    );
                    // Load elem = temp_array[j].
                    let elem = JSGraphAssembler::load_element(
                        this as *mut JSGraphAssembler,
                        &raw const element_access,
                        TNode::from_t_node_fixed_array(temp_array),
                        j,
                    );
                    // Lowering the call can add eager deopts on its inputs, e.g. argument
                    // conversions for an inlined Wasm comparefn.  Earlier comparefn calls
                    // may have had side effects, so these deopts must not resume before
                    // the sort.
                    GraphAssembler::checkpoint(
                        this as *mut GraphAssembler,
                        sort_continue_from_snapshot_eager_frame_state(&raw const frame_state_params),
                    );
                    let comparefn_this = TNode::<Object>::from_t_node_undefined(JSGraphAssembler::undefined_constant(
                        this as *mut JSGraphAssembler,
                    ));
                    let cmp_result = JSCallReducerAssembler::js_call2(
                        this as *mut JSCallReducerAssembler,
                        comparefn,
                        comparefn_this,
                        pivot,
                        elem,
                        sort_continue_from_snapshot_lazy_frame_state(&raw const frame_state_params),
                    );
                    // Re-establish dominating frame state after js_call for
                    // speculative_to_number below.  Hoisting this Checkpoint out of the
                    // loop is unsafe: the js_call's effect chain wipes the dominating
                    // frame state, and Turboshaft's graph builder DCHECKs that a
                    // dominating frame state exists for speculative_to_number.
                    GraphAssembler::checkpoint(
                        this as *mut GraphAssembler,
                        sort_continue_from_snapshot_eager_frame_state(&raw const frame_state_params),
                    );
                    // Convert comparefn result to a number.
                    let cmp_num = JSCallReducerAssembler::speculative_to_number(
                        this as *mut JSCallReducerAssembler,
                        cmp_result,
                        NumberOperationHint::NumberOrOddball,
                    );
                    // If cmp >= 0: insertion point found; exit.
                    GraphAssembler::goto_if_not_node(
                        this as *mut GraphAssembler,
                        JSGraphAssembler::number_less_than(
                            this as *mut JSGraphAssembler,
                            cmp_num,
                            JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                        )
                        .to_node_ptr(),
                        inner_exit,
                    );
                    // cmp < 0: shift elem right: temp_array[j+1] = elem.
                    let gap = JSGraphAssembler::number_add(
                        this as *mut JSGraphAssembler,
                        j,
                        JSGraphAssembler::one_constant(this as *mut JSGraphAssembler),
                    );
                    JSGraphAssembler::store_element(
                        this as *mut JSGraphAssembler,
                        &raw const element_access,
                        temp_array.to_node_ptr(),
                        gap.to_node_ptr(),
                        elem.to_node_ptr(),
                    );
                    // Store pivot at temp_array[j] to keep temp_array a valid
                    // permutation of the original elements at every cmp call boundary.
                    // The next iteration reads temp_array[j-1], so overwriting [j] is
                    // benign; on inner-loop exit pivot is at temp_array[j_exit + 1].
                    JSGraphAssembler::store_element(
                        this as *mut JSGraphAssembler,
                        &raw const element_access,
                        temp_array.to_node_ptr(),
                        j.to_node_ptr(),
                        pivot.to_node_ptr(),
                    );
                    // j--
                    GraphAssembler::goto(
                        this as *mut GraphAssembler,
                        inner_header,
                        JSGraphAssembler::number_add(
                            this as *mut JSGraphAssembler,
                            j,
                            JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, -1.0),
                        ),
                    );
                }
                GraphAssembler::bind(this as *mut GraphAssembler, inner_exit);
                // i++
                GraphAssembler::goto(
                    this as *mut GraphAssembler,
                    outer_header,
                    JSGraphAssembler::number_add(
                        this as *mut JSGraphAssembler,
                        i,
                        JSGraphAssembler::one_constant(this as *mut JSGraphAssembler),
                    ),
                );
            }
            GraphAssembler::bind(this as *mut GraphAssembler, outer_exit);
            // Guard: comparefn side effects may have changed the receiver's map or
            // length.  Check once here before the copy-back (the sort loop only
            // touches the temp array, so in-loop checks are unnecessary).
            GraphAssembler::checkpoint(
                this as *mut GraphAssembler,
                sort_continue_from_snapshot_eager_frame_state(&raw const frame_state_params),
            );
            JSCallReducerAssembler::maybe_insert_map_checks(
                this as *mut JSCallReducerAssembler,
                inference,
                has_stability_dependency,
            );
            let current_length = TNode::<Number>::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
            JSGraphAssembler::check_if(
                this as *mut JSGraphAssembler,
                JSGraphAssembler::number_equal(this as *mut JSGraphAssembler, current_length, original_length)
                    .to_node_ptr(),
                DeoptimizeReason::ArrayLengthChanged,
                JSCallReducerAssembler::feedback(this as *const JSCallReducerAssembler),
            );
            // Re-load the elements pointer: comparefn may have grown/shrunk the
            // backing store via push/pop, replacing receiver.elements.  The map and
            // length checks above don't catch a same-length push-then-pop sequence.
            let mut writable_elements = Self::load_elements(this, TNode::from_t_node_js_array(receiver));
            // Ensure the elements backing store isn't COW before we write into it.
            // Array literals share a COW FixedArray; writing back without copying it
            // first would corrupt every other invocation of the literal site.
            // FixedDoubleArray has no COW form, so PACKED_DOUBLE is exempt.
            if is_smi_or_object_elements_kind(kind) {
                writable_elements = GraphAssembler::add_node_as::<FixedArrayBase>(
                    this as *mut GraphAssembler,
                    TFGraph::new_node_t_node_effect(
                        GraphAssembler::graph(this as *const GraphAssembler),
                        SimplifiedOperatorBuilder::ensure_writable_fast_elements(JSGraphAssembler::simplified(
                            this as *mut JSGraphAssembler,
                        )),
                        receiver,
                        writable_elements,
                        GraphAssembler::effect(this as *const GraphAssembler),
                        GraphAssembler::control(this as *const GraphAssembler),
                    ),
                );
            }
            // Copy-back: elements[k] = temp_array[k] for k in [0, length).
            {
                rt::temp!(t, ForBuilder0);
                rt::temp!(t_2, function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>);
                JSCallReducerAssembler::for_zero_until(t.p(), this as *mut JSCallReducerAssembler, original_length);
                ForBuilder0::do_(t.live(), {
                    function::<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>::construct(
                        t_2.p(),
                        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3 {
                            this_: this,
                            element_access: &raw mut element_access,
                            temp_array: &raw mut temp_array,
                            writable_elements: &raw mut writable_elements,
                            kind: &raw mut kind,
                        },
                    );
                    t_2.live()
                });
            }
            GraphAssembler::goto_graph_assembler_label(this as *mut GraphAssembler, done_label);
        }
        // Slow path: call the generic sort builtin.
        GraphAssembler::bind(this as *mut GraphAssembler, slow_label);
        let mut n = JSCallNode::new(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler));
        let p = JSCallNode::parameters(&raw const n);
        // Use DisallowSpeculation so JSCallReducer does not re-reduce this
        // call, avoiding infinite recursion.
        let mut op = JSOperatorBuilder::call(
            JSGraphAssembler::javascript(this as *const JSGraphAssembler),
            JSCallOrConstructNode::arity_for_argc(1) as usize,
            CallParameters::frequency(p),
            CallParameters::feedback(p),
            ConvertReceiverMode::NotNullOrUndefined,
            SpeculationMode::DisallowSpeculation,
            CallFeedbackRelation::Target,
        );
        let mut sort_builtin =
            Node::input_at(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler), 0);
        {
            rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                t.p(),
                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure {
                    this_: this,
                    op: &raw mut op,
                    sort_builtin: &raw mut sort_builtin,
                    receiver: &raw mut receiver,
                    comparefn: &raw mut comparefn,
                    n: &raw mut n,
                    outer_frame_state: &raw mut outer_frame_state,
                },
            );
            JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live());
        }
        GraphAssembler::goto_graph_assembler_label(this as *mut GraphAssembler, done_label);
        GraphAssembler::bind(this as *mut GraphAssembler, done_label);
        TNode::from_t_node_js_array(receiver)
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_reduce(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        direction: ArrayReduceDirection,
        shared: SharedFunctionInfoRef,
    ) -> TNode<Object> {
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut frame_state_params = ReduceFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            direction,
            context,
            target,
            outer_frame_state,
        };
        let mut original_length = TNode::<Number>::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        // Set up variable behavior depending on the reduction kind (left/right).
        rt::scoped!(
            function_3<*mut TNode<Number>, TNode<Number>>,
            step = function_3::<*mut TNode<Number>, TNode<Number>>::new()
        );
        rt::scoped!(
            function_3<*mut TNode<Number>, TNode<Boolean>>,
            cond = function_3::<*mut TNode<Number>, TNode<Boolean>>::new()
        );
        let mut zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let mut one = JSGraphAssembler::one_constant(this as *mut JSGraphAssembler);
        let mut k: TNode<Number>;
        if matches!(direction, ArrayReduceDirection::Left) {
            k = zero;
            function_3::assign_move_(
                &raw mut step,
                &mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3 {
                    this_: this,
                    one: &raw mut one,
                },
            );
            function_3::assign_move_(
                &raw mut cond,
                &mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4 {
                    this_: this,
                    original_length: &raw mut original_length,
                },
            );
        } else {
            k = JSGraphAssembler::number_subtract(this as *mut JSGraphAssembler, original_length, one);
            function_3::assign_move_(
                &raw mut step,
                &mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5 {
                    this_: this,
                    one: &raw mut one,
                },
            );
            function_3::assign_move_(
                &raw mut cond,
                &mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6 {
                    this_: this,
                    zero: &raw mut zero,
                },
            );
        }
        JSCallReducerAssembler::throw_if_not_callable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            reduce_pre_loop_lazy_frame_state(
                &raw const frame_state_params,
                TNode::from_t_node_js_array(receiver),
                fncallback,
                TNode::from_t_node_number(k),
                original_length,
            ),
        );
        // Set initial accumulator value.
        let accumulator: TNode<Object> =
            if JSCallReducerAssembler::argument_count(this as *const JSCallReducerAssembler) > 1 {
                JSCallReducerAssembler::argument(this as *const JSCallReducerAssembler, 1)
            } else {
                // The initial value was not specified by the user. In this case, the first
                // (or last in the case of reduceRight) non-holey value of the array is
                // used. Loop until we find it. If not found, trigger a deopt.
                // TODO(jgruber): The deopt does not seem necessary. Instead we could simply
                // throw the type_error here from optimized code.
                let mut found_initial_element = rt::room!(GraphAssemblerLabel<2>);
                GraphAssembler::make_label_with_2_reps(
                    &raw mut found_initial_element,
                    this as *mut GraphAssembler,
                    MachineRepresentation::Tagged,
                    MachineRepresentation::Tagged,
                );
                {
                    rt::temp!(t, ForBuilder0);
                    rt::temp!(t_2, function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>);
                    JSCallReducerAssembler::forever(t.p(), this as *mut JSCallReducerAssembler, k, &raw const step);
                    ForBuilder0::do_(t.live(), {
                        function::<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>::construct(
                            t_2.p(),
                            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure {
                                this_: this,
                                frame_state_params: &raw mut frame_state_params,
                                receiver: &raw mut receiver,
                                fncallback: &raw mut fncallback,
                                original_length: &raw mut original_length,
                                cond: &raw mut cond,
                                kind: &raw mut kind,
                                found_initial_element: &raw mut found_initial_element,
                            },
                        );
                        t_2.live()
                    });
                }
                GraphAssembler::unreachable(this as *mut GraphAssembler); // The loop is exited either by deopt or a jump to below.
                // TODO(jgruber): This manual fiddling with blocks could be avoided by
                // implementing a `break` mechanic for loop builders.
                GraphAssembler::bind(this as *mut GraphAssembler, &raw mut found_initial_element);
                k = function_3::call_2(
                    &raw const step,
                    GraphAssemblerLabel::phi_at_as::<Number>(&raw mut found_initial_element, 0),
                );
                GraphAssemblerLabel::phi_at_as::<Object>(&raw mut found_initial_element, 1)
            };
        let result: TNode<Object> = {
            rt::temp!(t, ForBuilder1);
            rt::temp!(t_2, function_5<__policy_func_117>);
            JSCallReducerAssembler::for1(
                t.p(),
                this as *mut JSCallReducerAssembler,
                k,
                &raw const cond,
                &raw const step,
                accumulator,
            );
            ForBuilder1::value(ForBuilder1::do_(t.live(), {
                function_5::<__policy_func_117>::construct(
                    t_2.p(),
                    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2 {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        receiver: &raw mut receiver,
                        fncallback: &raw mut fncallback,
                        original_length: &raw mut original_length,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        step: &raw mut step,
                    },
                );
                t_2.live()
            }))
        };
        result
    }
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode<Number>) {
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            reduce_pre_loop_eager_frame_state(
                (*this).frame_state_params,
                TNode::from_t_node_js_array(*(*this).receiver),
                *(*this).fncallback,
                *(*this).original_length,
            ),
        );
        JSGraphAssembler::check_if(
            (*this).this_ as *mut JSGraphAssembler,
            function_3::call_2((*this).cond, k).to_node_ptr(),
            DeoptimizeReason::NoInitialElement,
            &FeedbackSource::new(),
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleNumber::assign_pair(&mut tie_with_2_args::<_, _, TupleNumber>(&raw mut k, &raw mut element), &raw mut t);
        rt::local!(
            GraphAssemblerLabel0,
            continue_label = GraphAssembler::make_label((*this).this_ as *mut GraphAssembler)
        );
        GraphAssembler::goto_if_2(
            (*this).this_ as *mut GraphAssembler,
            IteratingArrayBuiltinReducerAssembler::hole_check((*this).this_, *(*this).kind, element).to_node_ptr(),
            continue_label,
        );
        GraphAssembler::goto_number(
            (*this).this_ as *mut GraphAssembler,
            (*this).found_initial_element,
            k,
            JSCallReducerAssembler::type_guard_non_internal((*this).this_ as *mut JSCallReducerAssembler, element),
        );
        GraphAssembler::bind((*this).this_ as *mut GraphAssembler, continue_label);
    }
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode<Number>, accumulator: *mut TNode<Object>) {
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            reduce_loop_eager_frame_state(
                (*this).frame_state_params,
                TNode::from_t_node_js_array(*(*this).receiver),
                *(*this).fncallback,
                TNode::from_t_node_number(k),
                *(*this).original_length,
                *accumulator,
            ),
        );
        // Deopt if the map has changed during the iteration.
        JSCallReducerAssembler::maybe_insert_map_checks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleNumber::assign_pair(&mut tie_with_2_args::<_, _, TupleNumber>(&raw mut k, &raw mut element), &raw mut t);
        let mut continue_label = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_with_rep(
            &raw mut continue_label,
            (*this).this_ as *mut GraphAssembler,
            MachineRepresentation::Tagged,
        );
        element = IteratingArrayBuiltinReducerAssembler::maybe_skip_hole(
            (*this).this_,
            element,
            *(*this).kind,
            &raw mut continue_label,
            *accumulator,
        );
        let next_k = function_3::call_2((*this).step, k);
        let next_accumulator = JSCallReducerAssembler::js_call4(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            TNode::from_t_node_undefined(JSGraphAssembler::undefined_constant((*this).this_ as *mut JSGraphAssembler)),
            *accumulator,
            element,
            TNode::from_t_node_number(k),
            TNode::from_t_node_js_array(*(*this).receiver),
            reduce_loop_lazy_frame_state(
                (*this).frame_state_params,
                TNode::from_t_node_js_array(*(*this).receiver),
                *(*this).fncallback,
                TNode::from_t_node_number(next_k),
                *(*this).original_length,
            ),
        );
        GraphAssembler::goto((*this).this_ as *mut GraphAssembler, &raw mut continue_label, next_accumulator);
        GraphAssembler::bind((*this).this_ as *mut GraphAssembler, &raw mut continue_label);
        *accumulator = GraphAssemblerLabel::phi_at_as(&raw mut continue_label, 0);
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_map(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        mut native_context: NativeContextRef,
        array_ctor: ObjectRef,
    ) -> TNode<JSArray> {
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 1);
        let mut original_length = TNode::<Number>::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        // If the array length >= MAX_FAST_ARRAY_LENGTH, then create_array
        // will create a dictionary. We should deopt in this case, and make sure
        // not to attempt inlining again.
        original_length = JSCallReducerAssembler::check_bounds(
            this as *mut JSCallReducerAssembler,
            TNode::from_t_node_number(original_length),
            JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, JSArray::MAX_FAST_ARRAY_LENGTH as f64),
            BytecodeGraphBuilderFlags::new(),
        );
        // Even though {JSCreateArray} is not marked as {NoThrow}, we can elide the
        // exceptional projections because it cannot throw with the given
        // parameters.

        // TBD
        let mut frame_state_params = MapFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            a: optional::new(),
            original_length: TNode::from_t_node_number(original_length),
        };
        let mut a = JSCallReducerAssembler::create_array_no_throw(
            this as *mut JSCallReducerAssembler,
            JSGraphAssembler::constant(this as *mut JSGraphAssembler, array_ctor),
            original_length,
            map_pre_loop_lazy_frame_state(&raw const frame_state_params),
        );
        optional::assign_value(&raw mut frame_state_params.a, a);
        JSCallReducerAssembler::throw_if_not_callable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            map_loop_lazy_frame_state(
                &raw const frame_state_params,
                JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
            ),
        );
        {
            rt::temp!(t, ForBuilder0);
            rt::temp!(t_2, function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>);
            JSCallReducerAssembler::for_zero_until(t.p(), this as *mut JSCallReducerAssembler, original_length);
            ForBuilder0::do_(t.live(), {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>::construct(
                    t_2.p(),
                    ReduceArrayPrototypeMapClosure {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        receiver: &raw mut receiver,
                        fncallback: &raw mut fncallback,
                        this_arg: &raw mut this_arg,
                        native_context: &raw mut native_context,
                        a: &raw mut a,
                    },
                );
                t_2.live()
            });
        }
        a
    }
}

impl ReduceArrayPrototypeMapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode<Number>) {
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            map_loop_eager_frame_state((*this).frame_state_params, k),
        );
        JSCallReducerAssembler::maybe_insert_map_checks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleNumber::assign_pair(&mut tie_with_2_args::<_, _, TupleNumber>(&raw mut k, &raw mut element), &raw mut t);
        rt::local!(
            GraphAssemblerLabel0,
            continue_label = GraphAssembler::make_label((*this).this_ as *mut GraphAssembler)
        );
        element = IteratingArrayBuiltinReducerAssembler::maybe_skip_hole_object(
            (*this).this_,
            element,
            *(*this).kind,
            continue_label,
        );
        let v = JSCallReducerAssembler::js_call3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::from_t_node_number(k),
            TNode::from_t_node_js_array(*(*this).receiver),
            map_loop_lazy_frame_state((*this).frame_state_params, k),
        );
        // The array {a} should be HOLEY_SMI_ELEMENTS because we'd only come into
        // this loop if the input array length is non-zero, and "new Array({x > 0})"
        // always produces a HOLEY array.
        let holey_double_map = NativeContextRef::get_initial_js_array_map(
            (*this).native_context,
            JSGraphAssembler::broker((*this).this_ as *const JSGraphAssembler),
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
        );
        let holey_map = NativeContextRef::get_initial_js_array_map(
            (*this).native_context,
            JSGraphAssembler::broker((*this).this_ as *const JSGraphAssembler),
            ElementsKind::HOLEY_ELEMENTS,
        );
        JSGraphAssembler::transition_and_store_element(
            (*this).this_ as *mut JSGraphAssembler,
            holey_double_map,
            holey_map,
            TNode::from_t_node_js_array(*(*this).a),
            k,
            v,
        );
        GraphAssembler::goto_graph_assembler_label((*this).this_ as *mut GraphAssembler, continue_label);
        GraphAssembler::bind((*this).this_ as *mut GraphAssembler, continue_label);
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_filter(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        native_context: NativeContextRef,
    ) -> TNode<JSArray> {
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 1);
        // The output array is packed (filter doesn't visit holes).
        let mut filtered_kind = get_packed_elements_kind(kind);
        if matches!(kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
            // Array may contain double-encoded undefineds that may be preserved by
            // the filter operation, so the output has to be holey, too.
            // TODO(nicohartmann, 385155404): We can consider starting with a
            // PACKED_DOUBLE_ELEMENTS and only transition to holey, when we actually
            // encounter an undefined.
            filtered_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
        }
        let mut a = JSCallReducerAssembler::allocate_empty_js_array(
            this as *mut JSCallReducerAssembler,
            filtered_kind,
            native_context,
        );
        let original_length = TNode::<Number>::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        let mut frame_state_params = FilterFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            a,
            original_length: TNode::from_t_node_number(original_length),
        };
        // This frame state doesn't ever call the deopt continuation, it's only
        // necessary to specify a continuation in order to handle the exceptional
        // case. We don't have all the values available to completely fill out
        // the checkpoint parameters yet, but that's okay because it'll never be
        // called.
        let zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        JSCallReducerAssembler::throw_if_not_callable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            filter_loop_lazy_frame_state(&raw const frame_state_params, zero, zero, TNode::from_t_node_number(zero)),
        );
        let initial_a_length = zero;
        {
            rt::temp!(t, ForBuilder1);
            rt::temp!(t_2, function_5<__policy_func_117>);
            JSCallReducerAssembler::for1_zero_until(
                t.p(),
                this as *mut JSCallReducerAssembler,
                original_length,
                TNode::from_t_node_number(initial_a_length),
            );
            ForBuilder1::value_is_unused(ForBuilder1::do_(t.live(), {
                function_5::<__policy_func_117>::construct(
                    t_2.p(),
                    ReduceArrayPrototypeFilterClosure {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        receiver: &raw mut receiver,
                        fncallback: &raw mut fncallback,
                        this_arg: &raw mut this_arg,
                        a: &raw mut a,
                    },
                );
                t_2.live()
            }));
        }
        a
    }
}

impl ReduceArrayPrototypeFilterClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode<Number>, a_length_object: *mut TNode<Object>) {
        let a_length = TNode::<Number>::unchecked_cast((*a_length_object).to_node_ptr());
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            filter_loop_eager_frame_state((*this).frame_state_params, k, a_length),
        );
        JSCallReducerAssembler::maybe_insert_map_checks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleNumber::assign_pair(&mut tie_with_2_args::<_, _, TupleNumber>(&raw mut k, &raw mut element), &raw mut t);
        let mut continue_label = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_with_rep(
            &raw mut continue_label,
            (*this).this_ as *mut GraphAssembler,
            MachineRepresentation::TaggedSigned,
        );
        element = IteratingArrayBuiltinReducerAssembler::maybe_skip_hole(
            (*this).this_,
            element,
            *(*this).kind,
            &raw mut continue_label,
            a_length,
        );
        let v = JSCallReducerAssembler::js_call3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::from_t_node_number(k),
            TNode::from_t_node_js_array(*(*this).receiver),
            filter_loop_lazy_frame_state((*this).frame_state_params, k, a_length, element),
        );
        // We need an eager frame state for right after the callback function
        // returned, just in case an attempt to grow the output array fails.
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            filter_loop_eager_post_callback_frame_state((*this).frame_state_params, k, a_length, element, v),
        );
        GraphAssembler::goto_if_not(
            (*this).this_ as *mut GraphAssembler,
            JSGraphAssembler::to_boolean((*this).this_ as *mut JSGraphAssembler, v).to_node_ptr(),
            &raw mut continue_label,
            a_length,
        );
        // Since the callback returned a trueish value, store the element in a.
        let a_length1 = JSCallReducerAssembler::type_guard_fixed_array_length(
            (*this).this_ as *mut JSCallReducerAssembler,
            TNode::from_t_node_number(a_length),
        );
        let mut elements = IteratingArrayBuiltinReducerAssembler::load_elements(
            (*this).this_,
            TNode::from_t_node_js_array(*(*this).a),
        );
        elements = JSGraphAssembler::maybe_grow_fast_elements(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).kind,
            &FeedbackSource::new(),
            *(*this).a,
            elements,
            a_length1,
            TNode::from_t_node_smi(IteratingArrayBuiltinReducerAssembler::load_fixed_array_base_length(
                (*this).this_,
                elements,
            )),
        );
        let new_a_length = JSCallReducerAssembler::number_inc((*this).this_ as *mut JSCallReducerAssembler, a_length1);
        IteratingArrayBuiltinReducerAssembler::store_js_array_length(
            (*this).this_,
            *(*this).a,
            new_a_length,
            *(*this).kind,
        );
        IteratingArrayBuiltinReducerAssembler::store_fixed_array_base_element(
            (*this).this_,
            elements,
            a_length1,
            element,
            *(*this).kind,
        );
        GraphAssembler::goto((*this).this_ as *mut GraphAssembler, &raw mut continue_label, new_a_length);
        GraphAssembler::bind((*this).this_ as *mut GraphAssembler, &raw mut continue_label);
        *a_length_object = TNode::unchecked_cast(GraphAssemblerLabel::phi_at(&raw mut continue_label, 0));
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_find(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        native_context: NativeContextRef,
        mut variant: ArrayFindVariant,
    ) -> TNode<Object> {
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 1);
        let original_length = TNode::<Number>::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        let mut frame_state_params = FindFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            original_length: TNode::from_t_node_number(original_length),
        };
        JSCallReducerAssembler::throw_if_not_callable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            find_loop_lazy_frame_state(
                &raw const frame_state_params,
                JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                variant,
            ),
        );
        let is_find_variant = matches!(variant, ArrayFindVariant::Find);
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_with_rep(&raw mut out, this as *mut GraphAssembler, MachineRepresentation::Tagged);
        {
            rt::temp!(t, ForBuilder0);
            rt::temp!(t_2, function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>);
            JSCallReducerAssembler::for_zero_until(t.p(), this as *mut JSCallReducerAssembler, original_length);
            ForBuilder0::do_(t.live(), {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>::construct(
                    t_2.p(),
                    ReduceArrayPrototypeFindClosure {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        variant: &raw mut variant,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        receiver: &raw mut receiver,
                        is_find_variant: &raw const is_find_variant,
                        fncallback: &raw mut fncallback,
                        this_arg: &raw mut this_arg,
                        out: &raw mut out,
                    },
                );
                t_2.live()
            });
        }
        // If the loop completed, the element was not found.
        let if_not_found_value: TNode<Object> = if is_find_variant {
            TNode::<Object>::unchecked_cast(
                JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler).to_node_ptr(),
            )
        } else {
            TNode::<Object>::unchecked_cast(
                JSGraphAssembler::minus_one_constant(this as *mut JSGraphAssembler).to_node_ptr(),
            )
        };
        GraphAssembler::goto(this as *mut GraphAssembler, &raw mut out, if_not_found_value);
        GraphAssembler::bind(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel::phi_at_as(&raw mut out, 0)
    }
}

impl ReduceArrayPrototypeFindClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode<Number>) {
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            find_loop_eager_frame_state((*this).frame_state_params, k, *(*this).variant),
        );
        JSCallReducerAssembler::maybe_insert_map_checks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleNumber::assign_pair(&mut tie_with_2_args::<_, _, TupleNumber>(&raw mut k, &raw mut element), &raw mut t);
        if is_holey_elements_kind(*(*this).kind) {
            element = JSCallReducerAssembler::convert_hole_to_undefined(
                (*this).this_ as *mut JSCallReducerAssembler,
                element,
                *(*this).kind,
            );
        }
        let if_found_value: TNode<Object> =
            if *(*this).is_find_variant { element } else { TNode::<Object>::from_t_node_number(k) };
        let next_k = JSCallReducerAssembler::number_inc((*this).this_ as *mut JSCallReducerAssembler, k);
        // The callback result states whether the desired element was found.
        let v = JSCallReducerAssembler::js_call3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::from_t_node_number(k),
            TNode::from_t_node_js_array(*(*this).receiver),
            find_loop_after_callback_lazy_frame_state(
                (*this).frame_state_params,
                next_k,
                if_found_value,
                *(*this).variant,
            ),
        );
        GraphAssembler::goto_if(
            (*this).this_ as *mut GraphAssembler,
            JSGraphAssembler::to_boolean((*this).this_ as *mut JSGraphAssembler, v).to_node_ptr(),
            (*this).out,
            if_found_value,
        );
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_every_some(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        native_context: NativeContextRef,
        mut variant: ArrayEverySomeVariant,
    ) -> TNode<Boolean> {
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 1);
        let original_length = TNode::<Number>::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        let mut frame_state_params = EverySomeFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            original_length: TNode::from_t_node_number(original_length),
        };
        JSCallReducerAssembler::throw_if_not_callable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            every_some_loop_lazy_frame_state(
                &raw const frame_state_params,
                JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                variant,
            ),
        );
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_with_rep(&raw mut out, this as *mut GraphAssembler, MachineRepresentation::Tagged);
        {
            rt::temp!(t, ForBuilder0);
            rt::temp!(t_2, function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>);
            JSCallReducerAssembler::for_zero_until(t.p(), this as *mut JSCallReducerAssembler, original_length);
            ForBuilder0::do_(t.live(), {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>::construct(
                    t_2.p(),
                    ReduceArrayPrototypeEverySomeClosure {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        variant: &raw mut variant,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        receiver: &raw mut receiver,
                        fncallback: &raw mut fncallback,
                        this_arg: &raw mut this_arg,
                        out: &raw mut out,
                    },
                );
                t_2.live()
            });
        }
        GraphAssembler::goto::<TNode<Boolean>>(
            this as *mut GraphAssembler,
            &raw mut out,
            if matches!(variant, ArrayEverySomeVariant::Every) {
                JSGraphAssembler::true_constant(this as *mut JSGraphAssembler)
            } else {
                JSGraphAssembler::false_constant(this as *mut JSGraphAssembler)
            },
        );
        GraphAssembler::bind(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel::phi_at_as(&raw mut out, 0)
    }
}

impl ReduceArrayPrototypeEverySomeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode<Number>) {
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            every_some_loop_eager_frame_state((*this).frame_state_params, k, *(*this).variant),
        );
        JSCallReducerAssembler::maybe_insert_map_checks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleNumber::assign_pair(&mut tie_with_2_args::<_, _, TupleNumber>(&raw mut k, &raw mut element), &raw mut t);
        rt::local!(
            GraphAssemblerLabel0,
            continue_label = GraphAssembler::make_label((*this).this_ as *mut GraphAssembler)
        );
        element = IteratingArrayBuiltinReducerAssembler::maybe_skip_hole_object(
            (*this).this_,
            element,
            *(*this).kind,
            continue_label,
        );
        let v = JSCallReducerAssembler::js_call3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::from_t_node_number(k),
            TNode::from_t_node_js_array(*(*this).receiver),
            every_some_loop_lazy_frame_state((*this).frame_state_params, k, *(*this).variant),
        );
        if matches!(*(*this).variant, ArrayEverySomeVariant::Every) {
            GraphAssembler::goto_if_not(
                (*this).this_ as *mut GraphAssembler,
                JSGraphAssembler::to_boolean((*this).this_ as *mut JSGraphAssembler, v).to_node_ptr(),
                (*this).out,
                JSGraphAssembler::false_constant((*this).this_ as *mut JSGraphAssembler),
            );
        } else {
            GraphAssembler::goto_if(
                (*this).this_ as *mut GraphAssembler,
                JSGraphAssembler::to_boolean((*this).this_ as *mut JSGraphAssembler, v).to_node_ptr(),
                (*this).out,
                JSGraphAssembler::true_constant((*this).this_ as *mut JSGraphAssembler),
            );
        }
        GraphAssembler::goto_graph_assembler_label((*this).this_ as *mut GraphAssembler, continue_label);
        GraphAssembler::bind((*this).this_ as *mut GraphAssembler, continue_label);
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_index_of_includes(
        this: *mut Self,
        kind: ElementsKind,
        variant: ArrayIndexOfIncludesVariant,
    ) -> TNode<Object> {
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let search_element = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut from_index =
            JSCallReducerAssembler::argument_or_zero_if_undefined(this as *mut JSCallReducerAssembler, 1);
        // TODO(jgruber): This currently only reduces to a stub call. Create a full
        // reduction (similar to other higher-order array builtins) instead of
        // lowering to a builtin call. E.g. Array.p.every and Array.p.some have almost
        // identical functionality.

        let mut length = TNode::<Number>::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        let elements = Self::load_elements(this, TNode::from_t_node_js_array(receiver));
        let have_from_index = JSCallReducerAssembler::argument_count(this as *const JSCallReducerAssembler) > 1;
        if have_from_index {
            let mut from_index_smi = JSCallReducerAssembler::check_smi(this as *mut JSCallReducerAssembler, from_index);
            // If the index is negative, it means the offset from the end and
            // therefore needs to be added to the length. If the result is still
            // negative, it needs to be clamped to 0.
            let cond = JSGraphAssembler::number_less_than(
                this as *mut JSGraphAssembler,
                TNode::from_t_node_smi(from_index_smi),
                JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
            );
            {
                rt::temp!(t, IfBuilder1<Number, Boolean>);
                rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
                rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
                JSGraphAssembler::select_if::<Number>(t.p(), this as *mut JSGraphAssembler, cond);
                from_index = TNode::<Object>::from_t_node_number(IfBuilder1::<Number, Boolean>::value::<
                    { PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 },
                >(IfBuilder1::expect_false(
                    IfBuilder1::else_(
                        IfBuilder1::<Number, Boolean>::then(t.live(), {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                                t_2.p(),
                                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure {
                                    this_: this,
                                    length: &raw mut length,
                                    from_index_smi: &raw mut from_index_smi,
                                },
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                                t_3.p(),
                                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2 {
                                    from_index_smi: &raw mut from_index_smi,
                                },
                            );
                            t_3.live()
                        },
                    ),
                )));
            }
        }
        JSCallReducerAssembler::call4(
            this as *mut JSCallReducerAssembler,
            &get_callable_for_array_index_of_includes(
                variant,
                kind,
                JSGraphAssembler::isolate(this as *const JSGraphAssembler),
            ),
            context,
            TNode::from_t_node_fixed_array_base(elements),
            search_element,
            TNode::from_t_node_number(length),
            from_index,
        )
    }
}

impl PromiseBuiltinReducerAssembler {
    pub unsafe fn reduce_promise_constructor(this: *mut Self, native_context: NativeContextRef) -> TNode<Object> {
        let n = JSConstructNode::new(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler));
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let mut context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = Self::target_input(this);
        let mut executor = JSCallOrConstructNode::argument(&raw const n.base, 0);
        let promise_shared = JSFunctionRef::shared(
            &NativeContextRef::promise_function(
                &raw const native_context,
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
            ),
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
        );
        let mut frame_state_params = PromiseCtorFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared: promise_shared,
            node_ptr: JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler),
            context,
            target,
            outer_frame_state,
        };
        // Insert a construct stub frame into the chain of frame states. This will
        // reconstruct the proper frame when deoptimizing within the constructor.
        // For the frame state, we only provide the executor parameter, even if more
        // arguments were passed. This is not observable from JS.
        let mut constructor_frame_state = promise_constructor_frame_state(
            &raw const frame_state_params,
            GraphAssembler::common(this as *const GraphAssembler),
            GraphAssembler::graph(this as *const GraphAssembler),
        );
        {
            rt::temp!(t, IfBuilder0);
            rt::temp!(t_2, function_6);
            JSGraphAssembler::if_not(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::object_is_callable(this as *mut JSGraphAssembler, executor),
            );
            IfBuilder0::expect_true(IfBuilder0::then(t.live(), {
                function_6::construct(
                    t_2.p(),
                    PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2 {
                        this_: this,
                        executor: &raw mut executor,
                        context: &raw mut context,
                        frame_state_params: &raw mut frame_state_params,
                        constructor_frame_state: &raw mut constructor_frame_state,
                    },
                );
                t_2.live()
            }));
        }
        let promise = Self::create_promise(this, context);
        // 8. CreatePromiseResolvingFunctions
        // Allocate a promise context for the closures below.
        let promise_context = Self::create_function_context(
            this,
            native_context,
            context,
            PromiseBuiltins::PROMISE_CONTEXT_LENGTH as i32,
        );
        Self::store_context_no_cell_slot(
            this,
            promise_context,
            PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as usize,
            TNode::from_t_node_js_promise(promise),
        );
        Self::store_context_no_cell_slot(
            this,
            promise_context,
            PromiseBuiltins::DEBUG_EVENT_SLOT as usize,
            TNode::from_t_node_boolean(JSGraphAssembler::true_constant(this as *mut JSGraphAssembler)),
        );
        // Allocate closures for the resolve and reject cases.
        let resolve_sfi = make_ref_handle::<_, SharedFunctionInfoRef>(
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
            Factory::promise_capability_default_resolve_shared_fun(Isolate::factory(JSHeapBroker::isolate(
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
            ))),
        );
        let mut resolve = Self::create_closure_from_builtin_shared_function_info(this, resolve_sfi, promise_context);
        let reject_sfi = make_ref_handle::<_, SharedFunctionInfoRef>(
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
            Factory::promise_capability_default_reject_shared_fun(Isolate::factory(JSHeapBroker::isolate(
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
            ))),
        );
        let mut reject = Self::create_closure_from_builtin_shared_function_info(this, reject_sfi, promise_context);
        let mut lazy_with_catch_frame_state = promise_constructor_lazy_with_catch_frame_state(
            &raw const frame_state_params,
            constructor_frame_state,
            promise,
            reject,
        );
        // 9. Call executor with both resolving functions.
        // 10a. Call reject if the call to executor threw.
        {
            rt::temp!(t, function_6);
            rt::temp!(t_2, TryCatchBuilder0);
            rt::temp!(t_3, function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)>>);
            JSCallReducerAssembler::try_(t_2.p(), this as *mut JSCallReducerAssembler, {
                function_6::construct(
                    t.p(),
                    PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure {
                        this_: this,
                        executor: &raw mut executor,
                        resolve: &raw mut resolve,
                        reject: &raw mut reject,
                        lazy_with_catch_frame_state: &raw mut lazy_with_catch_frame_state,
                    },
                );
                t.live()
            });
            TryCatchBuilder0::catch(t_2.live(), {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)>>::construct(
                    t_3.p(),
                    PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3 {
                        this_: this,
                        reject: &raw mut reject,
                        lazy_with_catch_frame_state: &raw mut lazy_with_catch_frame_state,
                    },
                );
                t_3.live()
            });
        }
        TNode::from_t_node_js_promise(promise)
    }
}

impl JSCallReducer {
    /// https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
    pub unsafe fn reduce_object_prototype_has_own_property(this: *mut Self, node: *mut Node) -> Reduction {
        let call_node = JSCallNode::new(node);
        let mut receiver = JSCallNode::receiver(&raw const call_node).to_node_ptr();
        let name = JSCallOrConstructNode::argument_or_undefined(&raw const call_node.base, 0, Self::jsgraph(this))
            .to_node_ptr();
        let mut effect = call_node.base.base.effect();
        let control = call_node.base.base.control();
        // We can optimize a call to Object.prototype.hasOwnProperty if it's being
        // used inside a fast-mode for..in, so for code like this:
        //
        //   for (name in receiver) {
        //     if (receiver.hasOwnProperty(name)) {
        //        ...
        //     }
        //   }
        //
        // If the for..in is in fast-mode, we know that the {receiver} has {name}
        // as own property, otherwise the enumeration wouldn't include it. The graph
        // constructed by the BytecodeGraphBuilder in this case looks like this:

        // receiver
        //  ^    ^
        //  |    |
        //  |    +-+
        //  |      |
        //  |   JSToObject
        //  |      ^
        //  |      |
        //  |   JSForInNext
        //  |      ^
        //  +----+ |
        //       | |
        //  js_call[hasOwnProperty]

        // We can constant-fold the {node} to True in this case, and insert
        // a (potentially redundant) map check to guard the fact that the
        // {receiver} map didn't change since the dominating JSForInNext. This
        // map check is only necessary when TurboFan cannot prove that there
        // is no observable side effect between the {JSForInNext} and the
        // {js_call} to Object.prototype.hasOwnProperty.
        //
        // Looking through {JSToObject(receiver)} is only valid when {receiver} is a
        // JSReceiver; for primitives, {JSToObject} allocates a distinct wrapper.
        if matches!(Node::opcode(name), IrOpcodeValue::JSForInNext) {
            let n = JSForInNextNode::new(name);
            if !matches!(ForInParameters::mode(n.parameters()), ForInMode::Generic) {
                let mut object = n.receiver().to_node_ptr();
                let cache_type = n.cache_type().to_node_ptr();
                let mut check_receiver = false;
                if matches!(Node::opcode(object), IrOpcodeValue::JSToObject)
                    && NodeProperties::get_value_input(object, 0) == receiver
                {
                    if !NodeProperties::can_be_primitive(Self::broker(this), receiver, effect) {
                        object = receiver;
                    } else if matches!(to_object_mode_of(Node::op(object)), ToObjectMode::ForInOrWith) {
                        object = receiver;
                        check_receiver = true;
                    }
                }
                if object == receiver {
                    if check_receiver {
                        receiver = Effect::assign(
                            &raw mut effect,
                            TFGraph::new_node_effect_node_control(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::check_receiver(Self::simplified(this)),
                                receiver,
                                effect,
                                control,
                            ),
                        );
                    }
                    // No need to repeat the map check if we can prove that there's no
                    // observable side effect between {effect} and {name].
                    if !NodeProperties::no_observable_side_effect_between(effect.base.to_node_ptr(), name) {
                        let receiver_map = Effect::assign(
                            &raw mut effect,
                            TFGraph::new_node_effect_node_control(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::load_field(
                                    Self::simplified(this),
                                    &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                                ),
                                receiver,
                                effect,
                                control,
                            ),
                        );
                        let check = TFGraph::new_node_with_2_nodes(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                            receiver_map,
                            cache_type,
                        );
                        Effect::assign(
                            &raw mut effect,
                            TFGraph::new_node_effect_node_control(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::check_if(
                                    Self::simplified(this),
                                    DeoptimizeReason::WrongMap,
                                    &FeedbackSource::new(),
                                ),
                                check,
                                effect,
                                control,
                            ),
                        );
                    }
                    let value = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
                    AdvancedReducer::replace_with_value(
                        this as *mut AdvancedReducer,
                        node,
                        value,
                        effect.base.to_node_ptr(),
                        control.base.to_node_ptr(),
                    );
                    return AdvancedReducer::replace(value);
                }
                // We can also optimize for this case below:

                // receiver(is a heap constant with fast map)
                //  ^
                //  |    object(all keys are enumerable)
                //  |      ^
                //  |      |
                //  |   JSForInNext
                //  |      ^
                //  +----+ |
                //       | |
                //  js_call[hasOwnProperty]

                // We can replace the {js_call} with several internalized string
                // comparisons.

                if matches!(Node::opcode(receiver), IrOpcodeValue::HeapConstant) {
                    rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
                    if !MapInference::have_maps(inference) {
                        return MapInference::no_change(inference);
                    }
                    let receiver_maps = MapInference::get_maps(inference);
                    if (*receiver_maps).size() == 1 {
                        let receiver_map = ZoneCompactSet::<MapRef>::begin(receiver_maps).deref();
                        let instance_type = MapRef::instance_type(&raw const receiver_map);
                        let nof = MapRef::number_of_own_descriptors(&raw const receiver_map);
                        // We set a heuristic value to limit the compare instructions number.
                        if nof > 4
                            || instance_type <= instance_types::LAST_SPECIAL_RECEIVER_TYPE
                            || MapRef::is_dictionary_map(&raw const receiver_map)
                        {
                            return MapInference::no_change(inference);
                        }
                        // Replace builtin call with several internalized string comparisons.
                        let p = JSCallNode::parameters(&raw const call_node);
                        MapInference::rely_on_maps_prefer_stability(
                            inference,
                            Self::dependencies(this),
                            Self::jsgraph(this),
                            &raw mut effect,
                            control,
                            CallParameters::feedback(p),
                        );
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
                            effect.base.to_node_ptr(),
                            control.base.to_node_ptr(),
                        );
                        let mut done = rt::room!(GraphAssemblerLabel<1>);
                        GraphAssembler::make_label_with_rep(
                            &raw mut done,
                            gasm as *mut GraphAssembler,
                            MachineRepresentation::Tagged,
                        );
                        let descriptor_array =
                            MapRef::instance_descriptors(&raw const receiver_map, Self::broker(this));
                        let mut range = InternalIndexRange::new(nof as usize);
                        let mut begin = InternalIndexRange::begin(&raw mut range);
                        let end = InternalIndexRange::end(&raw mut range);
                        while begin.ne(end) {
                            let key_index = InternalIndex::deref(&raw mut begin);
                            let receiver_key = DescriptorArrayRef::get_property_key(
                                &raw const descriptor_array,
                                Self::broker(this),
                                key_index,
                            );
                            let lhs = JSGraph::heap_constant_no_hole(
                                Self::jsgraph(this),
                                Handle::from_handle(NameRef::object(&raw const receiver_key)),
                            );
                            GraphAssembler::goto_if(
                                gasm as *mut GraphAssembler,
                                JSGraphAssembler::reference_equal(
                                    gasm,
                                    TNode::unchecked_cast(lhs),
                                    TNode::unchecked_cast(name),
                                )
                                .to_node_ptr(),
                                &raw mut done,
                                JSGraphAssembler::true_constant(gasm),
                            );
                            InternalIndex::inc(&raw mut begin);
                        }
                        GraphAssembler::goto(
                            gasm as *mut GraphAssembler,
                            &raw mut done,
                            JSGraphAssembler::false_constant(gasm),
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
                    }
                    return MapInference::no_change(inference);
                }
            }
        }
        Reducer::no_change()
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_js_call_with_array_like_or_spread_of_empty(
        this: *mut Self,
        mut generated_calls_with_array_like_or_spread: *mut UnorderedSetNodeAllocator,
    ) -> TNode<Object> {
        let mut n = JSCallWithArrayLikeOrSpreadNode::new(Self::node_ptr(this));
        let p = JSCallWithArrayLikeOrSpreadNode::parameters(&raw const n);
        let arguments_list = JSCallOrConstructNode::last_argument(&raw const n.base);
        // Check that arguments_list's prototype is still an array prototype.
        let map = JSGraphAssembler::load_map(
            this as *mut JSGraphAssembler,
            TNode::unchecked_cast(arguments_list.to_node_ptr()),
        );
        let proto = TNode::<HeapObject>::unchecked_cast(JSGraphAssembler::load_field_node(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_map_prototype(),
            map.to_node_ptr(),
        ));
        let initial_array_prototype = JSGraphAssembler::heap_constant(
            this as *mut JSGraphAssembler,
            Handle::from_handle(JSObjectRef::object(&NativeContextRef::initial_array_prototype(
                &JSHeapBroker::target_native_context(JSGraphAssembler::broker(this as *const JSGraphAssembler)),
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
            ))),
        );
        let check = JSGraphAssembler::reference_equal(
            this as *mut JSGraphAssembler,
            TNode::from_t_node_heap_object(proto),
            TNode::from_t_node_heap_object(initial_array_prototype),
        );
        JSGraphAssembler::check_if(
            this as *mut JSGraphAssembler,
            check.to_node_ptr(),
            DeoptimizeReason::WrongMap,
            CallParameters::feedback(p),
        );
        // Turn the JSCallWithArrayLike or JSCallWithSpread roughly into:
        //
        //      "arguments_list array is still empty?"
        //               |
        //               |
        //            Branch
        //           /      \
        //          /        \
        //      if_true      if_false
        //         |          |
        //         |          |
        //      js_call    JSCallWithArrayLike/JSCallWithSpread
        //          \        /
        //           \      /
        //            Merge

        let length = TNode::<Number>::unchecked_cast(JSGraphAssembler::load_field_node(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_js_array_length_with_elements_kind(ElementsKind::NO_ELEMENTS),
            arguments_list.to_node_ptr(),
        ));
        {
            rt::temp!(t, IfBuilder1<Object, Boolean>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            JSGraphAssembler::select_if::<Object>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::number_equal(
                    this as *mut JSGraphAssembler,
                    length,
                    JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                ),
            );
            IfBuilder1::<Object, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                IfBuilder1::expect_false(IfBuilder1::else_(
                    IfBuilder1::<Object, Boolean>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                            t_2.p(),
                            JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure {
                                this_: this,
                                n: &raw mut n,
                                p,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                            t_3.p(),
                            JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2 {
                                this_: this,
                                generated_calls_with_array_like_or_spread:
                                    &raw mut generated_calls_with_array_like_or_spread,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

impl JSCallReducer {
    pub unsafe fn reduce_array_iterator(
        this: *mut Self,
        node: *mut Node,
        array_kind: ArrayIteratorKind,
        iteration_kind: IterationKind,
    ) -> Reduction {
        let n = JSCallNode::new(node);
        let receiver = JSCallNode::receiver(&raw const n).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        // Check if we know that {receiver} is a valid JSReceiver.
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are_js_receiver(inference) {
            return Reducer::no_change();
        }
        // TypedArray iteration is stricter: it throws if the receiver is not a typed
        // array. So don't bother optimizing in that case.
        if matches!(array_kind, ArrayIteratorKind::TypedArray)
            && !MapInference::all_of_instance_types_are(inference, instance_types::JS_TYPED_ARRAY_TYPE)
        {
            return Reducer::no_change();
        }
        if matches!(array_kind, ArrayIteratorKind::TypedArray) {
            // Make sure we deopt when the JSArrayBuffer is detached.
            if !CompilationDependencies::depend_on_array_buffer_detaching_protector(Self::dependencies(this)) {
                let p = call_parameters_of(Node::op(node));
                if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
                    return Reducer::no_change();
                }
                rt::object!(elements_kinds = SetElementsKind::construct());
                let range = MapInference::get_maps(inference);
                let mut begin = ZoneCompactSet::<MapRef>::begin(range);
                let end = ZoneCompactSet::<MapRef>::end(range);
                while begin.ne(end) {
                    let map = begin.deref();
                    SetElementsKind::insert_move_4(elements_kinds, &mut MapRef::elements_kind(&raw const map));
                    ZoneCompactSetConstIterator::inc(&raw mut begin);
                }
                // The following detach check is built with the given {elements_kinds} in
                // mind, so we have to install dependency on those.
                MapInference::rely_on_maps_prefer_stability(
                    inference,
                    Self::dependencies(this),
                    Self::jsgraph(this),
                    &raw mut effect,
                    control,
                    CallParameters::feedback(call_parameters_of(Node::op(node))),
                );
                rt::object!(a = JSCallReducerAssembler::construct(this, node, ptr::null_mut(), ptr::null_mut()));
                {
                    rt::temp!(t, SetElementsKind);
                    JSGraphAssembler::check_if_typed_array_was_detached_or_out_of_bounds(
                        a as *mut JSGraphAssembler,
                        TNode::unchecked_cast(receiver),
                        {
                            SetElementsKind::construct_move(t.p(), elements_kinds);
                            t.live()
                        },
                        CallParameters::feedback(p),
                    );
                }
                let mut t = Self::release_effect_and_control_from_assembler(this, a);
                TupleEffect::assign_pair(
                    &mut tie_with_2_args::<_, _, TupleEffect>(&raw mut effect, &raw mut control),
                    &raw mut t,
                );
            }
        }
        // JSCreateArrayIterator doesn't have control output, so we bypass the old
        // js_call node on the control chain.
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, node, node, control.base.to_node_ptr());
        // Morph the {node} into a JSCreateArrayIterator with the given {kind}.
        Node::replace_input(node, 0, receiver);
        Node::replace_input(node, 1, context);
        Node::replace_input(node, 2, effect.base.to_node_ptr());
        Node::replace_input(node, 3, control.base.to_node_ptr());
        Node::trim_input_count(node, 4);
        NodeProperties::change_op(
            node,
            JSOperatorBuilder::create_array_iterator(Self::javascript(this), iteration_kind),
        );
        Reducer::changed(node)
    }
}

impl JSCallReducer {
    pub unsafe fn reduce_array_buffer_view_byte_length_accessor(
        this: *mut Self,
        node: *mut Node,
        instance_type: InstanceType,
        builtin: Builtin,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        let receiver = NodeProperties::get_value_input(node, 1);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are(inference, instance_type) {
            return MapInference::no_change(inference);
        }
        rt::object!(elements_kinds = SetElementsKind::construct());
        let mut maybe_rab_gsab = false;
        if instance_type == instance_types::JS_TYPED_ARRAY_TYPE {
            let range = MapInference::get_maps(inference);
            let mut begin = ZoneCompactSet::<MapRef>::begin(range);
            let end = ZoneCompactSet::<MapRef>::end(range);
            while begin.ne(end) {
                let map = begin.deref();
                let kind = MapRef::elements_kind(&raw const map);
                SetElementsKind::insert_copy_4(elements_kinds, &raw const kind);
                if is_rab_gsab_typed_array_elements_kind(kind) {
                    maybe_rab_gsab = true;
                }
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
        }
        if !maybe_rab_gsab {
            // We do not perform any change depending on this inference.
            MapInference::no_change(inference);
            // Call default implementation for non-rab/gsab TAs.
            return Self::reduce_array_buffer_view_accessor(
                this,
                node,
                instance_type,
                &AccessBuilder::for_js_array_buffer_view_byte_length(),
                builtin,
            );
        }
        let p = call_parameters_of(Node::op(node));
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return MapInference::no_change(inference);
        }
        MapInference::rely_on_maps_prefer_stability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        let depended_on_detaching_protector =
            CompilationDependencies::depend_on_array_buffer_detaching_protector(Self::dependencies(this));
        if !depended_on_detaching_protector && instance_type == instance_types::JS_DATA_VIEW_TYPE {
            // DataView prototype accessors throw on detached ArrayBuffers instead of
            // return 0, so skip the optimization.
            //
            // TODO(turbofan): Ideally we would bail out if the buffer is actually
            // detached.
            return MapInference::no_change(inference);
        }
        rt::object!(a = JSCallReducerAssembler::construct(this, node, ptr::null_mut(), ptr::null_mut()));
        let typed_array = TNode::<JSTypedArray>::unchecked_cast(receiver);
        let mut length: TNode<Number> = {
            rt::temp!(t, SetElementsKind);
            JSGraphAssembler::array_buffer_view_byte_length(
                a as *mut JSGraphAssembler,
                TNode::from_t_node_js_typed_array(typed_array),
                instance_type,
                {
                    SetElementsKind::construct_move(t.p(), elements_kinds);
                    t.live()
                },
                JSCallReducerAssembler::context_input(a),
            )
        };
        if !depended_on_detaching_protector {
            {
                rt::temp!(t, IfBuilder1<Number, Word32T>);
                rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
                rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
                JSGraphAssembler::machine_select_if::<Number>(
                    t.p(),
                    a as *mut JSGraphAssembler,
                    JSGraphAssembler::array_buffer_view_detached_bit(
                        a as *mut JSGraphAssembler,
                        TNode::from_t_node_js_typed_array(typed_array),
                    ),
                );
                length = IfBuilder1::<Number, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                    IfBuilder1::expect_false(IfBuilder1::else_(
                        IfBuilder1::<Number, Word32T>::then(t.live(), {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                                t_2.p(),
                                JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure { a },
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                                t_3.p(),
                                JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2 {
                                    length: &raw mut length,
                                },
                            );
                            t_3.live()
                        },
                    )),
                );
            }
        }
        Self::replace_with_subgraph(this, a, length.to_node_ptr())
    }
}

impl JSCallReducer {
    pub unsafe fn reduce_typed_array_prototype_length(this: *mut Self, node: *mut Node) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference)
            || !MapInference::all_of_instance_types_are(inference, instance_types::JS_TYPED_ARRAY_TYPE)
        {
            return MapInference::no_change(inference);
        }
        rt::object!(elements_kinds = SetElementsKind::construct());
        let mut maybe_rab_gsab = false;
        let range = MapInference::get_maps(inference);
        let mut begin = ZoneCompactSet::<MapRef>::begin(range);
        let end = ZoneCompactSet::<MapRef>::end(range);
        while begin.ne(end) {
            let map = begin.deref();
            let kind = MapRef::elements_kind(&raw const map);
            SetElementsKind::insert_copy_4(elements_kinds, &raw const kind);
            if is_rab_gsab_typed_array_elements_kind(kind) {
                maybe_rab_gsab = true;
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        if !maybe_rab_gsab {
            // We do not perform any change depending on this inference.
            MapInference::no_change(inference);
            // Call default implementation for non-rab/gsab TAs.
            return Self::reduce_array_buffer_view_accessor(
                this,
                node,
                instance_types::JS_TYPED_ARRAY_TYPE,
                &AccessBuilder::for_js_typed_array_byte_length(),
                builtin::TypedArrayPrototypeLength,
            );
        }
        if !MapInference::rely_on_maps_via_stability(inference, Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        rt::object!(a = JSCallReducerAssembler::construct(this, node, ptr::null_mut(), ptr::null_mut()));
        let typed_array = TNode::<JSTypedArray>::unchecked_cast(receiver);
        let mut length: TNode<Number> = {
            rt::temp!(t, SetElementsKind);
            SetElementsKind::construct_move(t.p(), elements_kinds);
            JSGraphAssembler::typed_array_length(
                a as *mut JSGraphAssembler,
                typed_array,
                t.live(),
                JSCallReducerAssembler::context_input(a),
            )
        };
        if !CompilationDependencies::depend_on_array_buffer_detaching_protector(Self::dependencies(this)) {
            {
                rt::temp!(t, IfBuilder1<Number, Word32T>);
                rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
                rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>);
                JSGraphAssembler::machine_select_if::<Number>(
                    t.p(),
                    a as *mut JSGraphAssembler,
                    JSGraphAssembler::array_buffer_view_detached_bit(
                        a as *mut JSGraphAssembler,
                        TNode::from_t_node_js_typed_array(typed_array),
                    ),
                );
                length = IfBuilder1::<Number, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                    IfBuilder1::expect_false(IfBuilder1::else_(
                        IfBuilder1::<Number, Word32T>::then(t.live(), {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                                t_2.p(),
                                JSCallReducerReduceTypedArrayPrototypeLengthClosure { a },
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>::construct(
                                t_3.p(),
                                JSCallReducerReduceTypedArrayPrototypeLengthClosure_2 { length: &raw mut length },
                            );
                            t_3.live()
                        },
                    )),
                );
            }
        }
        Self::replace_with_subgraph(this, a, length.to_node_ptr())
    }
}

impl JSCallReducer {
    /// https://tc39.es/ecma262/#sec-date.prototype.getdate
    /// https://tc39.es/ecma262/#sec-date.prototype.getday
    /// https://tc39.es/ecma262/#sec-date.prototype.getfullyear
    /// https://tc39.es/ecma262/#sec-date.prototype.gethours
    /// https://tc39.es/ecma262/#sec-date.prototype.getminutes
    /// https://tc39.es/ecma262/#sec-date.prototype.getmonth
    /// https://tc39.es/ecma262/#sec-date.prototype.getseconds
    pub unsafe fn reduce_date_prototype_get_field(
        this: *mut Self,
        node: *mut Node,
        field: JSDateFieldIndex,
    ) -> Reduction {
        if !V8_FLAGS.turbofan_inline_date_accessors.to_value() {
            return Reducer::no_change();
        }
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference)
            || !MapInference::all_of_instance_types_are(inference, instance_types::JS_DATE_TYPE)
        {
            return Reducer::no_change();
        }
        if !CompilationDependencies::depend_on_no_date_time_configuration_change_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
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
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        let value = JSGraphAssembler::load_field::<Object>(
            gasm,
            &AccessBuilder::for_js_date_field(field),
            TNode::unchecked_cast(receiver),
        )
        .to_node_ptr();
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }
}
