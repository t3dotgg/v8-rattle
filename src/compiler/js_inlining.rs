// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-inlining.cc, src/compiler/js-inlining.h

use std::ptr;
use crate::lib::memory::allocator;
use crate::lib::optional::NULLOPT;
use crate::lib::ostream::{shl, shl_2, shl_4, shl_ptr};
use crate::lib::string::string;
use crate::lib::tuple::tuple_2;
use crate::src::base::flags::BytecodeGraphBuilderFlags;
use crate::src::base::logging::{check, check_eq, unreachable, v8_fatal};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{BranchHint, MAX_UINT16, RELAXED_LOAD, is_sloppy};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::bytecode_graph_builder::{build_graph_from_bytecode, bytecode_graph_builder_flag};
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, FrameState, SparseInputMask, StartNode, call_descriptor_of,
    parameter_index_of,
};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame_states::{
    FrameStateType, OutputFrameStateCombine, create_js_wasm_call_builtin_continuation_frame_state,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    FeedbackCellRef, OptionalBytecodeArrayRef, OptionalSharedFunctionInfoRef, SharedFunctionInfoRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_operator::{
    CallFrequency, JSCallNode, JSCallOrConstructNode, JSConstructNode, JSCreateClosureNode, JSOperatorBuilder,
    JSWasmCallNode, call_parameters_of,
};
use crate::src::compiler::node::{Effect, Node};
use crate::src::compiler::node_matchers::HeapObjectMatcher;
use crate::src::compiler::node_observer::ObserveNodeInfo;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::{FieldAccess, SimplifiedOperatorBuilder, feedback_cell_of};
use crate::src::compiler::turbofan_graph::{SubgraphScope, TFGraph};
use crate::src::compiler::turboshaft::utils::any_of;
use crate::src::compiler::wasm_compiler::{build_inlined_js_to_wasm_wrapper, try_wasm_inlining};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_shared_function_info_inlineability;
use crate::src::copies::lib::ostream::{shl_shared_function_info_ref, shl_string_2};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::function_kind::{is_class_constructor, is_constructable, is_derived_constructor};
use crate::src::objects::shared_function_info::SharedFunctionInfoInlineability;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::Union;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::names_provider::{FunctionNamesBehavior, IndexAsComment};
use crate::src::wasm::string_builder::StringBuilder;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::{WasmImportData, WasmInternalFunction, WasmTrustedInstanceData};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::NodeVector;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::opcodes::IrOpcode};

/// The JSInliner provides the core graph inlining machinery. Note that this
/// class only deals with the mechanics of how to inline one graph into another,
/// heuristics that decide what and how much to inline are beyond its scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliner {
    pub base: AdvancedReducer,
    pub local_zone: Ptr<Zone>,
    pub info: Ptr<OptimizedCompilationInfo>,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub source_positions: Ptr<SourcePositionTable>,
    pub node_origins: Ptr<NodeOriginTable>,
    pub wasm_native_module: Ptr<NativeModule>,
    /// Inline not only the wasm wrapper but also the wasm function itself if
    /// inlining into JavaScript is supported and the function is small enough.
    pub inline_wasm_fct_if_supported: bool,
}

rt::derives!(JSInliner, base: AdvancedReducer);

impl JSInliner {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInlineResult {
    pub can_inline_body: bool,
    pub body_start: Ptr<Node>,
    pub body_end: Ptr<Node>,
}

impl JSInliner {
    #[inline]
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        local_zone: Ptr<Zone>,
        info: Ptr<OptimizedCompilationInfo>,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
        source_positions: Ptr<SourcePositionTable>,
        node_origins: Ptr<NodeOriginTable>,
        wasm_native_module: Ptr<NativeModule>,
        inline_wasm_fct_if_supported: bool,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(JS_INLINER_VTABLE));
        self.m().local_zone = local_zone;
        self.m().info = info;
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
        self.m().source_positions = source_positions;
        self.m().node_origins = node_origins;
        self.m().wasm_native_module = wasm_native_module;
        self.m().inline_wasm_fct_if_supported = inline_wasm_fct_if_supported;
        // In case WebAssembly is disabled.
        rt::dcheck!(!self.inline_wasm_fct_if_supported || !self.wasm_native_module.is_null());
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"JSInliner".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction { unreachable!() }

    #[inline]
    pub unsafe fn wasm_function_name_for_trace(ret: Ptr<string>, native_module: Ptr<NativeModule>, fct_index: i32) {
        rt::object!(builder = StringBuilder::construct());
        native_module.get_names_provider().print_function_name(
            builder,
            fct_index as u32,
            FunctionNamesBehavior::WasmInternal,
            IndexAsComment::DontPrintIndex,
        );
        if builder.length() == 0 {
            *ret.m() = string::with_value(c"<no name>".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        *ret.m() = string::with_value_and_n(builder.start(), builder.length(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.local_zone }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    /// TODO(neis): Make heap broker a component of JSGraph?
    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph.isolate() }
}

impl WasmInlineResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { can_inline_body: false, body_start: Ptr::null(), body_end: Ptr::null() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInlinerVtable {
    pub destroy: unsafe fn(*mut JSInliner),
    pub delete: unsafe fn(*mut JSInliner),
    pub reducer_name: unsafe fn(*const JSInliner) -> *const i8,
    pub finalize: unsafe fn(*mut JSInliner),
    pub reduce: unsafe fn(*mut JSInliner, *mut Node) -> Reduction,
}

pub static JS_INLINER_VTABLE: rt::Const<(rt::VTable<JSInlinerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSInlinerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

/// This is just to avoid some corner cases, especially since we allow recursive
/// inlining.
pub const MAX_DEPTH_FOR_INLINING: i32 = 50;

/// Provides convenience accessors for the common layout of nodes having either
/// the {js_call} or the {JSConstruct} operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallAccessor {
    pub call: Ptr<Node>,
}

impl JSCallAccessor {
    #[inline]
    // DCHECK(call->opcode() == IrOpcode::JSCall || call->opcode() == IrOpcode::JSConstruct);
    pub unsafe fn new(call: Ptr<Node>) -> Self { Self { call } }

    #[inline]
    pub unsafe fn target(self) -> Ptr<Node> { self.call.input_at(JSCallOrConstructNode::target_index()) }

    #[inline]
    pub unsafe fn receiver(self) -> Ptr<Node> { JSCallNode::new(self.call).receiver().to_node_ptr() }

    #[inline]
    pub unsafe fn frame_state(self) -> FrameState { FrameState::new(NodeProperties::get_frame_state_input(self.call)) }

    #[inline]
    pub unsafe fn argument_count(self) -> i32 {
        if matches!(self.call.opcode(), IrOpcodeValue::JSCall) {
            JSCallNode::new(self.call).argument_count()
        } else {
            JSConstructNode::new(self.call).argument_count()
        }
    }

    #[inline]
    pub unsafe fn frequency(self) -> Ptr<CallFrequency> {
        if matches!(self.call.opcode(), IrOpcodeValue::JSCall) {
            JSCallNode::new(self.call).parameters().frequency()
        } else {
            JSConstructNode::new(self.call).parameters().frequency()
        }
    }
}

impl JSInliner {
    pub unsafe fn inline_js_wasm_call(
        &self,
        call: Ptr<Node>,
        new_target: Ptr<Node>,
        context: Ptr<Node>,
        frame_state: Ptr<Node>,
        start: StartNode,
        end: Ptr<Node>,
        exception_target: Ptr<Node>,
        uncaught_subcalls: Ptr<NodeVector>,
    ) -> Reduction {
        let n = JSWasmCallNode::new(call);
        self.inline_call(
            call,
            new_target,
            context,
            frame_state,
            start,
            end,
            exception_target,
            uncaught_subcalls,
            n.parameters().arity_without_implicit_args(),
        )
    }

    pub unsafe fn inline_call(
        &self,
        call: Ptr<Node>,
        new_target: Ptr<Node>,
        context: Ptr<Node>,
        frame_state: Ptr<Node>,
        start: StartNode,
        end: Ptr<Node>,
        exception_target: Ptr<Node>,
        uncaught_subcalls: Ptr<NodeVector>,
        argument_count: i32,
    ) -> Reduction {
        rt::dcheck!(
            !IrOpcode::is_inlinee_opcode(call.opcode()) || argument_count == JSCallAccessor::new(call).argument_count()
        );
        // The scheduler is smart enough to place our code; we just ensure {control}
        // becomes the control input of the start of the inlinee, and {effect} becomes
        // the effect input of the start of the inlinee.
        let control = NodeProperties::get_control_input(call, 0);
        let effect = NodeProperties::get_effect_input(call, 0);
        let inlinee_new_target_index = start.new_target_output_index();
        let inlinee_arity_index = start.arg_count_output_index();
        let inlinee_context_index = start.context_output_index();
        // {inliner_inputs} counts the target, receiver/new_target, and arguments; but
        // not feedback vector, context, effect or control.
        let inliner_inputs = argument_count
            .wrapping_add(JSCallOrConstructNode::EXTRA_INPUT_COUNT)
            .wrapping_sub(JSCallOrConstructNode::FEEDBACK_VECTOR_INPUT_COUNT);
        // Iterate over all uses of the start node.
        let range = start.base.base.use_edges();
        let begin = range.begin();
        let end_2 = range.end();
        while begin.ne(end_2) {
            let edge = begin.deref();
            let use_ = edge.from();
            match use_.opcode() {
                IrOpcodeValue::Parameter => {
                    let index: i32 = 1i32.wrapping_add(parameter_index_of(use_.op()));
                    rt::dcheck!(index <= inlinee_context_index);
                    if index < inliner_inputs && index < inlinee_new_target_index {
                        // There is an input from the call, and the index is a value
                        // projection but not the context, so rewire the input.
                        self.replace_with_replacement(use_, call.input_at(index));
                    } else if index == inlinee_new_target_index {
                        // The projection is requesting the new target value.
                        self.replace_with_replacement(use_, new_target);
                    } else if index == inlinee_arity_index {
                        // The projection is requesting the number of arguments.
                        self.replace_with_replacement(use_, self.jsgraph().constant_no_hole(argument_count as f64));
                    } else if index == inlinee_context_index {
                        // The projection is requesting the inlinee function context.
                        self.replace_with_replacement(use_, context);
                    } else {
                        // Using the dispatch handle here isn't currently supported.
                        // DCHECK_NE(index, start.DispatchHandleOutputIndex());
                        // Call has fewer arguments than required, fill with undefined.
                        self.replace_with_replacement(use_, self.jsgraph().undefined_constant().to_node_ptr());
                    }
                }
                _ => {
                    if NodeProperties::is_effect_edge(edge) {
                        edge.update_to(effect);
                    } else if NodeProperties::is_control_edge(edge) {
                        edge.update_to(control);
                    } else if NodeProperties::is_frame_state_edge(edge) {
                        edge.update_to(frame_state);
                    } else {
                        unreachable!();
                    }
                }
            }
            begin.inc();
        }
        if !exception_target.is_null() {
            // Link uncaught calls in the inlinee to {exception_target}
            let subcall_count = uncaught_subcalls.size() as i32;
            if subcall_count > 0 {
                if V8_FLAGS.trace_turbo_inlining.to_value() {
                    rt::object!(t = StdoutStream::construct());
                    shl::<_, 2>(
                        shl::<_, 42>(
                            shl::<_, 41>(
                                shl_2(shl::<_, 18>(t, Ptr::new(rt::literal(b"Inlinee contains \0"))), subcall_count),
                                Ptr::new(rt::literal(b" calls without local exception handler; \0")),
                            ),
                            Ptr::new(rt::literal(b"linking to surrounding exception handler.\0")),
                        ),
                        Ptr::new(rt::literal(b"\n\0")),
                    );
                }
            }
            let on_exception_nodes = NodeVector::new(self.local_zone);
            for subcall in rt::values(uncaught_subcalls.begin(), uncaught_subcalls.end()) {
                let on_success = self.graph().new_node_with_node(self.common().if_success(), subcall);
                NodeProperties::replace_uses(subcall, subcall, subcall, on_success, Ptr::null());
                NodeProperties::replace_control_input(on_success, subcall, 0);
                let on_exception = self.graph().new_node_with_2_nodes(self.common().if_exception(), subcall, subcall);
                on_exception_nodes.push_back_copy(on_exception.p());
            }
            // DCHECK_EQ(subcall_count, static_cast<int>(on_exception_nodes.size()));
            if subcall_count > 0 {
                let control_output = self.graph().new_node_with_input_count(
                    self.common().merge(subcall_count),
                    subcall_count,
                    on_exception_nodes.front_mut(),
                    false,
                );
                let values_effects = NodeVector::new(self.local_zone);
                values_effects.assign_other(on_exception_nodes.p());
                values_effects.push_back_copy(control_output.p());
                let value_output = self.graph().new_node_with_input_count(
                    self.common().phi(MachineRepresentation::Tagged, subcall_count),
                    subcall_count.wrapping_add(1),
                    values_effects.front_mut(),
                    false,
                );
                let effect_output = self.graph().new_node_with_input_count(
                    self.common().effect_phi(subcall_count),
                    subcall_count.wrapping_add(1),
                    values_effects.front_mut(),
                    false,
                );
                self.replace_with_value(exception_target, value_output, effect_output, control_output);
            } else {
                self.replace_with_value(exception_target, exception_target, exception_target, self.jsgraph().dead());
            }
        }
        let values = NodeVector::new(self.local_zone);
        let effects = NodeVector::new(self.local_zone);
        let controls = NodeVector::new(self.local_zone);
        let range_2 = end.inputs();
        let begin_2 = range_2.begin();
        let end_3 = range_2.end();
        while begin_2.ne(end_3) {
            let input = begin_2.deref();
            match input.opcode() {
                IrOpcodeValue::Return => {
                    values.push_back(Ptr::to(&mut NodeProperties::get_value_input(input, 1)));
                    effects.push_back(Ptr::to(&mut NodeProperties::get_effect_input(input, 0)));
                    controls.push_back(Ptr::to(&mut NodeProperties::get_control_input(input, 0)));
                }
                IrOpcodeValue::Deoptimize | IrOpcodeValue::Terminate | IrOpcodeValue::Throw => {
                    self.merge_control_to_end(self.graph(), self.common(), input);
                }
                _ => {
                    unreachable!();
                }
            }
            begin_2.inc();
        }
        // DCHECK_EQ(values.size(), effects.size());
        // DCHECK_EQ(values.size(), controls.size());
        // Depending on whether the inlinee produces a value, we either replace value
        // uses with said value or kill value uses if no value can be returned.
        if !values.empty() {
            let input_count = controls.size() as i32;
            let control_output = self.graph().new_node_with_input_count(
                self.common().merge(input_count),
                input_count,
                controls.front_mut(),
                false,
            );
            values.push_back_copy(control_output.p());
            effects.push_back_copy(control_output.p());
            let value_output = self.graph().new_node_with_input_count(
                self.common().phi(MachineRepresentation::Tagged, input_count),
                values.size() as i32,
                values.front_mut(),
                false,
            );
            let effect_output = self.graph().new_node_with_input_count(
                self.common().effect_phi(input_count),
                effects.size() as i32,
                effects.front_mut(),
                false,
            );
            self.replace_with_value(call, value_output, effect_output, control_output);
            Reducer::changed(value_output)
        } else {
            self.replace_with_value(call, self.jsgraph().dead(), self.jsgraph().dead(), self.jsgraph().dead());
            Reducer::changed(call)
        }
    }

    /// TODO(victorgomes): This function is used to create 3 *quite* different
    /// artificial frame states, we should perhaps split it into three different
    /// functions.
    pub unsafe fn create_artificial_frame_state(
        &self,
        node: Ptr<Node>,
        outer_frame_state: FrameState,
        argument_count: i32,
        frame_state_type: FrameStateType,
        shared: SharedFunctionInfoRef,
        maybe_bytecode_array: OptionalBytecodeArrayRef,
        mut context: Ptr<Node>,
        mut callee: Ptr<Node>,
    ) -> FrameState {
        let argument_count_with_receiver =
            argument_count.wrapping_add(JSCallOrConstructNode::RECEIVER_OR_NEW_TARGET_INPUT_COUNT);
        let _cmp = argument_count_with_receiver <= MAX_UINT16;
        rt::check!(_cmp, v8_fatal, c"argument_count_with_receiver <= kMaxUInt16");
        let mut bytecode_array_handle = Handle_2::<BytecodeArray>::new();
        if maybe_bytecode_array.has_value() {
            bytecode_array_handle = Ptr::to(&mut maybe_bytecode_array.arrow()).arrow().object();
        }
        let state_info = self.common().create_frame_state_function_info(
            frame_state_type,
            argument_count_with_receiver as u16,
            0,
            0,
            shared.object(),
            bytecode_array_handle,
        );
        let op = self.common().frame_state(BytecodeOffset::none(), OutputFrameStateCombine::ignore(), state_info);
        let op0 = self.common().state_values(0, SparseInputMask::dense());
        let node0 = self.graph().new_node_2(op0);
        let skip_params = matches!(frame_state_type, FrameStateType::WasmInlinedIntoJS);
        let params_node: Ptr<Node> = if skip_params {
            // For wasm inlined into JS the frame state doesn't need to be used for
            // deopts. Also, due to different calling conventions, there isn't a
            // receiver at input 1. We still need to store an undefined node here as the
            // code requires this state values to have at least 1 entry.
            // TODO(mliedtke): Can we clean up the FrameState handling, so that wasm
            // inline FrameStates are closer to JS FrameStates without affecting
            // performance?
            let op_param = self.common().state_values(1, SparseInputMask::dense());
            self.graph().new_node_operator_t_node(op_param, self.jsgraph().undefined_constant())
        } else {
            let params = NodeVector::new(self.local_zone);
            params.push_back(Ptr::to(&mut node.input_at(JSCallOrConstructNode::receiver_or_new_target_index())));
            for i in 0..argument_count {
                params.push_back(Ptr::to(&mut node.input_at(JSCallOrConstructNode::argument_index(i))));
            }
            let op_param = self.common().state_values(params.size() as i32, SparseInputMask::dense());
            self.graph().new_node_with_input_count(op_param, params.size() as i32, params.front_mut(), false)
        };
        if context.is_null() {
            context = self.jsgraph().undefined_constant().to_node_ptr();
        }
        if callee.is_null() {
            callee = node.input_at(JSCallOrConstructNode::target_index());
        }
        FrameState::new(self.graph().new_node_node_node_node_6(
            op,
            params_node,
            node0,
            node0,
            context,
            callee,
            outer_frame_state,
        ))
    }
}

pub unsafe fn needs_implicit_receiver(shared_info: SharedFunctionInfoRef) -> bool {
    !shared_info.construct_as_builtin() && !is_derived_constructor(shared_info.kind())
}

impl JSInliner {
    /// Determines whether the call target of the given call {node} is statically
    /// known and can be used as an inlining candidate. The {SharedFunctionInfo} of
    /// the call target is provided (the exact closure might be unknown).
    pub unsafe fn determine_call_target(&self, node: Ptr<Node>) -> OptionalSharedFunctionInfoRef {
        rt::dcheck!(IrOpcode::is_inlinee_opcode(node.opcode()));
        let target = node.input_at(JSCallOrConstructNode::target_index());
        let match_ = HeapObjectMatcher::new(target);
        // This reducer can handle both normal function calls as well a constructor
        // calls whenever the target is a constant function object, as follows:
        //  - js_call(target:constant, receiver, args..., vector)
        //  - JSConstruct(target:constant, new.target, args..., vector)
        if match_.has_resolved_value() && match_.ref_(self.broker()).is_js_function() {
            let function = match_.ref_(self.broker()).as_js_function();
            // The function might have not been called yet.
            if !function.feedback_vector(self.broker()).has_value() {
                return OptionalSharedFunctionInfoRef::from_nullopt_t(NULLOPT);
            }
            // Disallow cross native-context inlining for now. This means that all parts
            // of the resulting code will operate on the same global object. This also
            // prevents cross context leaks, where we could inline functions from a
            // different context and hold on to that context (and closure) from the code
            // object.
            // TODO(turbofan): We might want to revisit this restriction later when we
            // have a need for this, and we know how to model different native contexts
            // in the same graph in a compositional way.
            if !function.native_context(self.broker()).equals(self.broker().target_native_context().base.base.base) {
                return OptionalSharedFunctionInfoRef::from_nullopt_t(NULLOPT);
            }
            return OptionalSharedFunctionInfoRef::from_ref_shared_function_info_ref(function.shared(self.broker()));
        }
        // This reducer can also handle calls where the target is statically known to
        // be the result of a closure instantiation operation, as follows:
        //  - js_call(JSCreateClosure[shared](context), receiver, args..., vector)
        //  - JSConstruct(JSCreateClosure[shared](context),
        //                new.target, args..., vector)
        if match_.is_js_create_closure() {
            let n = JSCreateClosureNode::new(target);
            let cell = n.get_feedback_cell_ref_checked(self.broker());
            return cell.shared_function_info(self.broker());
        } else if match_.is_check_closure() {
            let cell = make_ref_handle::<_, FeedbackCellRef>(self.broker(), feedback_cell_of(match_.op()));
            return cell.shared_function_info(self.broker());
        }
        OptionalSharedFunctionInfoRef::from_nullopt_t(NULLOPT)
    }

    /// Determines statically known information about the call target (assuming that
    /// the call target is known according to {determine_call_target} above). The
    /// following static information is provided:
    ///  - context         : The context (as SSA value) bound by the call target.
    ///  - feedback_vector : The target is guaranteed to use this feedback vector.
    pub unsafe fn determine_call_context(&self, node: Ptr<Node>, context_out: Ptr<Ptr<Node>>) -> FeedbackCellRef {
        rt::dcheck!(IrOpcode::is_inlinee_opcode(node.opcode()));
        let target = node.input_at(JSCallOrConstructNode::target_index());
        let match_ = HeapObjectMatcher::new(target);
        if match_.has_resolved_value() && match_.ref_(self.broker()).is_js_function() {
            let function = match_.ref_(self.broker()).as_js_function();
            // This was already ensured by determine_call_target
            check!(
                function.feedback_vector(self.broker()).has_value(),
                c"function.feedback_vector(broker()).has_value()"
            );
            // The inlinee specializes to the context from the JSFunction object.
            *context_out.m() =
                self.jsgraph().constant_no_hole_object_ref(function.context(self.broker()).base.base, self.broker());
            return function.raw_feedback_cell(self.broker());
        }
        if match_.is_js_create_closure() {
            // Load the feedback vector of the target by looking up its vector cell at
            // the instantiation site (we only decide to inline if it's populated).
            let n = JSCreateClosureNode::new(target);
            let cell = n.get_feedback_cell_ref_checked(self.broker());
            // The inlinee uses the locally provided context at instantiation.
            *context_out.m() = NodeProperties::get_context_input(match_.node());
            return cell;
        } else if match_.is_check_closure() {
            let cell = make_ref_handle::<_, FeedbackCellRef>(self.broker(), feedback_cell_of(match_.op()));
            let mut effect = NodeProperties::get_effect_input(node, 0);
            let control = NodeProperties::get_control_input(node, 0);
            {
                let mut t = rt::room!(FieldAccess);
                effect = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field({
                        t = AccessBuilder::for_js_function_context();
                        t.p()
                    }),
                    match_.node(),
                    effect,
                    control,
                );
                *context_out.m() = effect;
            }
            NodeProperties::replace_effect_input(node, effect, 0);
            return cell;
        }
        // Must succeed.
        unreachable!()
    }

    pub unsafe fn try_wasm_inlining(&self, call_node: Ptr<JSWasmCallNode>) -> WasmInlineResult {
        let wasm_call_params = call_node.parameters();
        let native_module = wasm_call_params.native_module();
        let fct_index = wasm_call_params.function_index();
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            let a = shl::<_, 3>(
                shl_2(shl::<_, 28>(t, Ptr::new(rt::literal(b"Considering Wasm function [\0"))), fct_index),
                Ptr::new(rt::literal(b"] \0")),
            );
            rt::object!(string, t_2 = Self::wasm_function_name_for_trace(native_module, fct_index));
            shl::<_, 2>(
                shl::<_, 14>(
                    shl_ptr(
                        shl::<_, 12>(shl_string_2(a, t_2), Ptr::new(rt::literal(b" of module \0"))),
                        wasm_call_params.native_module(),
                    ),
                    Ptr::new(rt::literal(b" for inlining\0")),
                ),
                Ptr::new(rt::literal(b"\n\0")),
            );
        }
        if native_module != self.wasm_native_module {
            // Inlining of multiple wasm modules into the same JS function is not
            // supported.
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 2>(
                    shl::<_, 65>(
                        t,
                        Ptr::new(rt::literal(b"- not inlining: another wasm module is already used for inlining\0")),
                    ),
                    Ptr::new(rt::literal(b"\n\0")),
                );
            }
            return WasmInlineResult { can_inline_body: false, body_start: Ptr::null(), body_end: Ptr::null() };
        }
        if NodeProperties::is_exceptional_call(call_node.to_node_ptr(), Ptr::null()) {
            // TODO(14034): It would be useful to also support inlining of wasm
            // functions if they are surrounded by a try block which requires further
            // work, so that the wasm trap gets forwarded to the corresponding catch
            // block.
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 2>(
                    shl::<_, 62>(
                        t,
                        Ptr::new(rt::literal(b"- not inlining: wasm inlining into try catch is not supported\0")),
                    ),
                    Ptr::new(rt::literal(b"\n\0")),
                );
            }
            return WasmInlineResult { can_inline_body: false, body_start: Ptr::null(), body_end: Ptr::null() };
        }
        let _graph_scope = rt::scoped(SubgraphScope::new(self.graph()));
        let call_pos = self.source_positions.get_source_position(call_node.to_node_ptr());
        // Calculate hypothetical inlining id, so if we can't inline, we do not add
        // the wasm function to the list of inlined functions.
        let inlining_id = self.info.inlined_functions().size() as i32;
        let can_inline_body =
            try_wasm_inlining(fct_index, native_module, inlining_id, self.jsgraph().cast(), self.source_positions);
        if can_inline_body {
            let actual_id =
                self.info.add_inlined_function(wasm_call_params.shared_fct_info().object(), Handle_2::new(), call_pos);
            check_eq!(inlining_id, actual_id, c"inlining_id == actual_id");
        }
        WasmInlineResult { can_inline_body, body_start: self.graph().start(), body_end: self.graph().end() }
    }

    pub unsafe fn reduce_js_wasm_call(&self, node: Ptr<Node>) -> Reduction {
        let call_node = JSWasmCallNode::new(node);
        let wasm_call_params = call_node.parameters();
        let fct_index = wasm_call_params.function_index();
        let native_module = wasm_call_params.native_module();
        let module = native_module.module();
        let sig = get_type_canonicalizer()
            .lookup_function_signature(module.canonical_sig_id(module.functions.index(fct_index as usize).sig_index));
        // Try "full" inlining of very simple wasm functions (mainly getters / setters
        // for wasm gc objects).
        let mut inline_result = WasmInlineResult::new();
        if self.inline_wasm_fct_if_supported && fct_index != -1 && !native_module.is_null() {
            inline_result = self.try_wasm_inlining(call_node.p());
        }
        // Create the subgraph for the wrapper inlinee.
        let wrapper_start_node: Ptr<Node>;
        let wrapper_end_node: Ptr<Node>;
        let subgraph_min_node_id: usize;
        {
            let _scope = rt::scoped(SubgraphScope::new(self.graph()));
            self.graph().set_end(Ptr::null());
            // Create a nested frame state inside the frame state attached to the
            // call; this will ensure that lazy deoptimizations at this point will
            // still return the result of the Wasm function call.
            let continuation_frame_state = create_js_wasm_call_builtin_continuation_frame_state(
                self.jsgraph(),
                call_node.context().to_node_ptr(),
                call_node.frame_state().to_node_ptr(),
                sig,
            )
            .to_node_ptr();
            // All the nodes inserted by the inlined subgraph will have
            // id >= subgraph_min_node_id. We use this later to avoid wire nodes that
            // are not inserted by the inlinee but were already part of the graph to the
            // surrounding exception handler, if present.
            subgraph_min_node_id = self.graph().node_count();
            let internal_function =
                <DirectHandle<WasmInternalFunction>>::from_handle(wasm_call_params.internal_function());
            let implicit_arg = Handle_2::<TrustedObject>::from_handle_wasm_trusted_instance_data(self.broker().canonical_persistent_handle::<Union<WasmTrustedInstanceData, WasmImportData>, _, Handle<Union<WasmTrustedInstanceData, WasmImportData>>>(internal_function.implicit_arg()));
            // DCHECK_IMPLIES(inline_result.can_inline_body, is_wasm_trusted_instance_data(*implicit_arg));
            build_inlined_js_to_wasm_wrapper(
                self.graph().zone(),
                self.jsgraph().cast(),
                sig,
                self.isolate(),
                continuation_frame_state,
                implicit_arg,
                internal_function.call_target(),
            );
            // Extract the inlinee start/end nodes.
            wrapper_start_node = self.graph().start();
            wrapper_end_node = self.graph().end();
        }
        let start = StartNode::new(wrapper_start_node);
        let mut exception_target: Ptr<Node> = Ptr::null();
        NodeProperties::is_exceptional_call(node, exception_target.p());
        // If we are inlining into a surrounding exception handler, we collect all
        // potentially throwing nodes within the inlinee that are not handled locally
        // by the inlinee itself. They are later wired into the surrounding handler.
        let uncaught_subcalls = NodeVector::new(self.local_zone);
        if !exception_target.is_null() {
            // Find all uncaught 'calls' in the inlinee.
            rt::local!(
                inlined_nodes = AllNodes::construct_with_end(self.local_zone, wrapper_end_node, self.graph(), true)
            );
            for subnode in rt::values(inlined_nodes.reachable.begin_mut(), inlined_nodes.reachable.end_mut()) {
                // Ignore nodes that are not part of the inlinee.
                if (subnode.id() as usize) < subgraph_min_node_id {
                    continue;
                }
                // Every possibly throwing node should get {if_success} and {if_exception}
                // projections, unless there already is local exception handling.
                if subnode.op().has_property(OperatorProperty::NoThrow) {
                    continue;
                }
                if !NodeProperties::is_exceptional_call(subnode, Ptr::null()) {
                    rt::dcheck!(2 == subnode.op().control_output_count());
                    uncaught_subcalls.push_back_copy(subnode.p());
                }
            }
        }
        // Search in inlined nodes for call to inline wasm.
        // Note: We can only inline wasm functions of a single wasm module into any
        // given JavaScript function (due to the WasmGCLowering being dependent on
        // module-specific type indices).
        let mut wasm_fct_call: Ptr<Node> = Ptr::null();
        if inline_result.can_inline_body {
            rt::local!(
                inlined_nodes = AllNodes::construct_with_end(self.local_zone, wrapper_end_node, self.graph(), true)
            );
            for subnode in rt::values(inlined_nodes.reachable.begin_mut(), inlined_nodes.reachable.end_mut()) {
                // Ignore nodes that are not part of the inlinee.
                if (subnode.id() as usize) < subgraph_min_node_id {
                    continue;
                }
                if matches!(subnode.opcode(), IrOpcodeValue::Call)
                    && call_descriptor_of(subnode.op()).is_any_wasm_function_call()
                {
                    wasm_fct_call = subnode;
                    break;
                }
            }
            rt::dcheck!(!wasm_fct_call.is_null());
        }
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let new_target = self.jsgraph().undefined_constant().to_node_ptr();
        // Inline the wasm wrapper.
        let r = self.inline_js_wasm_call(
            node,
            new_target,
            context,
            frame_state,
            start,
            wrapper_end_node,
            exception_target,
            uncaught_subcalls.p(),
        );
        // Inline the wrapped wasm body if supported.
        if inline_result.can_inline_body {
            self.inline_wasm_function(
                wasm_fct_call,
                inline_result.body_start,
                inline_result.body_end,
                call_node.frame_state().to_node_ptr(),
                wasm_call_params.shared_fct_info(),
                call_node.argument_count(),
                context,
            );
        }
        r
    }

    pub unsafe fn inline_wasm_function(
        &self,
        call: Ptr<Node>,
        inlinee_start: Ptr<Node>,
        inlinee_end: Ptr<Node>,
        frame_state: Ptr<Node>,
        shared_fct_info: SharedFunctionInfoRef,
        mut argument_count: i32,
        context: Ptr<Node>,
    ) {
        // TODO(14034): This is very similar to what is done for wasm inlining inside
        // another wasm function. Can we reuse some of its code?
        // 1) Rewire function entry.
        let control = NodeProperties::get_control_input(call, 0);
        let mut effect = NodeProperties::get_effect_input(call, 0);
        // Add checkpoint with artificial Framestate for inlined wasm function.
        // Treat the call as having no arguments. The arguments are not needed for
        // stack trace creation and it costs runtime to save them at the checkpoint.
        argument_count = 0;
        // We do not have a proper callee JSFunction object.
        let callee = self.jsgraph().undefined_constant().to_node_ptr();
        let frame_state_inside = self
            .create_artificial_frame_state(
                call,
                FrameState::new(frame_state),
                argument_count,
                FrameStateType::WasmInlinedIntoJS,
                shared_fct_info,
                OptionalBytecodeArrayRef::new(),
                context,
                callee,
            )
            .to_node_ptr();
        let check_point =
            self.graph().new_node_with_3_nodes(self.common().checkpoint(), frame_state_inside, effect, control);
        effect = check_point;
        let range = inlinee_start.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                let use_ = edge.from();
                if use_.is_null() {
                    break 'next;
                }
                match use_.opcode() {
                    IrOpcodeValue::Parameter => {
                        // Index 0 is the callee node.
                        let index: i32 = 1i32.wrapping_add(parameter_index_of(use_.op()));
                        let arg = NodeProperties::get_value_input(call, index);
                        self.replace_with_replacement(use_, arg);
                    }
                    _ => {
                        if NodeProperties::is_effect_edge(edge) {
                            edge.update_to(effect);
                        } else if NodeProperties::is_control_edge(edge) {
                            // Projections pointing to the inlinee start are floating
                            // control. They should point to the graph's start.
                            edge.update_to(if matches!(use_.opcode(), IrOpcodeValue::Projection) {
                                self.graph().start()
                            } else {
                                control
                            });
                        } else {
                            unreachable!();
                        }
                        self.revisit(edge.from());
                    }
                }
            }
            begin.inc();
        }
        // 2) Handle all graph terminators for the callee.
        // Special case here: There is only one call terminator.
        rt::dcheck!(inlinee_end.inputs().count() == 1);
        let terminator = inlinee_end.inputs().begin().deref();
        rt::dcheck!(matches!(terminator.opcode(), IrOpcodeValue::Return));
        inlinee_end.kill();
        // 3) Rewire unhandled calls to the handler.
        // This is not supported yet resulting in exceptional calls being treated
        // as non-inlineable.
        rt::dcheck!(!NodeProperties::is_exceptional_call(call, Ptr::null()));
        // 4) Handle return values.
        let return_values = terminator.input_count();
        rt::dcheck!(return_values >= 3);
        rt::dcheck!(return_values <= 4);
        // Subtract effect, control and drop count.
        let return_count = return_values.wrapping_sub(3);
        let effect_output = terminator.input_at(return_count.wrapping_add(1));
        let control_output = terminator.input_at(return_count.wrapping_add(2));
        let range_2 = call.use_edges();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let use_edge = begin_2.deref();
            if NodeProperties::is_value_edge(use_edge) {
                let use_ = use_edge.from();
                // There is at most one value edge.
                self.replace_with_value(
                    use_,
                    if return_count == 1 {
                        terminator.input_at(1)
                    } else {
                        self.jsgraph().undefined_constant().to_node_ptr()
                    },
                    Ptr::null(),
                    Ptr::null(),
                );
            }
            begin_2.inc();
        }
        // All value inputs are replaced by the above loop, so it is ok to use
        // Dead() as a dummy for value replacement.
        self.replace_with_value(call, self.jsgraph().dead(), effect_output, control_output);
    }

    /// Can be used by inlining heuristics or by testing code directly, without
    /// using the above generic reducer interface of the inlining machinery.
    pub unsafe fn reduce_js_call(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(IrOpcode::is_inlinee_opcode(node.opcode()));
        rt::dcheck!(!matches!(node.opcode(), IrOpcodeValue::JSWasmCall));
        let call = JSCallAccessor::new(node);
        if node.input_count() > Code::MAX_ARGUMENTS - 10 {
            // We don't attempt to inline calls with too many inputs (note that we
            // subtract this {kMaxArgumentsSafetyBuffer} so that we still have some
            // place left to add FrameState, receiver and whatever other input is
            // necessary), since a lot of things can go wrong when doing this, including
            // create_artificial_frame_state having too many inputs, Turboshaft needing to
            // bail out because the max input count for a node in Turboshaft is lower as
            // in Turbofan, and other assumptions about max input count being broken.
            return Reducer::no_change();
        }
        // Determine the call target.
        let shared_info = self.determine_call_target(node);
        if !shared_info.has_value() {
            return Reducer::no_change();
        }
        let outer_shared_info = make_ref_handle::<_, SharedFunctionInfoRef>(self.broker(), self.info.shared_info());
        let inlineability =
            Ptr::to(&mut shared_info.arrow()).arrow().get_inlineability(CodeKind::TURBOFAN_JS, self.broker());
        if !matches!(inlineability, SharedFunctionInfoInlineability::IsInlineable) {
            // The function is no longer inlineable. The only way this can happen is if
            // the function had its optimization disabled in the meantime, e.g. because
            // another optimization job failed too often.
            let _cmp = cmp_eq_impl_lhs_shared_function_info_inlineability(
                inlineability,
                any_of::<tuple_2<Ptr<SharedFunctionInfoInlineability>, Ptr<SharedFunctionInfoInlineability>>>::new(
                    Ptr::to(&mut SharedFunctionInfoInlineability::HasOptimizationDisabled),
                    Ptr::to(&mut SharedFunctionInfoInlineability::MayContainBreakPoints),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"inlineability == turboshaft::any_of(SharedFunctionInfo::kHasOptimizationDisabled, SharedFunctionInfo::kMayContainBreakPoints)");
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 2>(
                    shl::<_, 70>(
                        shl_shared_function_info_ref(
                            shl::<_, 7>(
                                shl_shared_function_info_ref(
                                    shl::<_, 14>(t, Ptr::new(rt::literal(b"Not inlining \0"))),
                                    shared_info.deref(),
                                ),
                                Ptr::new(rt::literal(b" into \0")),
                            ),
                            outer_shared_info,
                        ),
                        Ptr::new(rt::literal(
                            b" because it had its optimization disabled or may contain breakpoints.\0",
                        )),
                    ),
                    Ptr::new(rt::literal(b"\n\0")),
                );
            }
            return Reducer::no_change();
        }
        // NOTE: Even though we bailout in the HasOptimizationDisabled case above, we
        // won't notice if the function's optimization is disabled after this point.

        // Constructor must be constructable.
        if matches!(node.opcode(), IrOpcodeValue::JSConstruct)
            && !is_constructable(Ptr::to(&mut shared_info.arrow()).arrow().kind())
        {
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 2>(
                    shl::<_, 43>(
                        shl_shared_function_info_ref(
                            shl::<_, 7>(
                                shl_shared_function_info_ref(
                                    shl::<_, 14>(t, Ptr::new(rt::literal(b"Not inlining \0"))),
                                    shared_info.deref(),
                                ),
                                Ptr::new(rt::literal(b" into \0")),
                            ),
                            outer_shared_info,
                        ),
                        Ptr::new(rt::literal(b" because constructor is not constructable.\0")),
                    ),
                    Ptr::new(rt::literal(b"\n\0")),
                );
            }
            return Reducer::no_change();
        }
        // Class constructors are callable, but [[Call]] will raise an exception.
        // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
        if matches!(node.opcode(), IrOpcodeValue::JSCall)
            && is_class_constructor(Ptr::to(&mut shared_info.arrow()).arrow().kind())
        {
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 2>(
                    shl::<_, 40>(
                        shl_shared_function_info_ref(
                            shl::<_, 7>(
                                shl_shared_function_info_ref(
                                    shl::<_, 14>(t, Ptr::new(rt::literal(b"Not inlining \0"))),
                                    shared_info.deref(),
                                ),
                                Ptr::new(rt::literal(b" into \0")),
                            ),
                            outer_shared_info,
                        ),
                        Ptr::new(rt::literal(b" because callee is a class constructor.\0")),
                    ),
                    Ptr::new(rt::literal(b"\n\0")),
                );
            }
            return Reducer::no_change();
        }
        // To ensure inlining always terminates, we have an upper limit on inlining
        // the nested calls.
        let mut nesting_level: i32 = 0;
        let mut frame_state = call.frame_state().to_node_ptr();
        while matches!(frame_state.opcode(), IrOpcodeValue::FrameState) {
            nesting_level = nesting_level.wrapping_add(1);
            if nesting_level > MAX_DEPTH_FOR_INLINING {
                if V8_FLAGS.trace_turbo_inlining.to_value() {
                    rt::object!(t = StdoutStream::construct());
                    shl::<_, 2>(
                        shl::<_, 68>(
                            shl_shared_function_info_ref(
                                shl::<_, 7>(
                                    shl_shared_function_info_ref(
                                        shl::<_, 14>(t, Ptr::new(rt::literal(b"Not inlining \0"))),
                                        shared_info.deref(),
                                    ),
                                    Ptr::new(rt::literal(b" into \0")),
                                ),
                                outer_shared_info,
                            ),
                            Ptr::new(rt::literal(
                                b" because call has exceeded the maximum depth for function inlining.\0",
                            )),
                        ),
                        Ptr::new(rt::literal(b"\n\0")),
                    );
                }
                return Reducer::no_change();
            }
            frame_state = FrameState::new(frame_state).outer_frame_state();
        }
        let mut exception_target: Ptr<Node> = Ptr::null();
        NodeProperties::is_exceptional_call(node, exception_target.p());
        // JSInliningHeuristic has already filtered candidates without a BytecodeArray
        // based on SharedFunctionInfoRef::get_inlineability. For the inlineable ones
        // (IsInlineable), the broker holds a reference to the bytecode array, which
        // prevents it from getting flushed.  Therefore, the following check should
        // always hold true.
        check!(Ptr::to(&mut shared_info.arrow()).arrow().is_compiled(), c"shared_info->is_compiled()");
        if self.info.source_positions()
            && !Ptr::to(&mut shared_info.arrow())
                .arrow()
                .object()
                .are_source_positions_available(self.broker().local_isolate_or_isolate())
        {
            // This case is expected to be very rare, since we generate source
            // positions for all functions when debugging or profiling are turned
            // on (see Isolate::needs_detailed_optimized_code_line_info). Source
            // positions should only be missing here if there is a race between 1)
            // enabling/disabling the debugger/profiler, and 2) this compile job.
            // In that case, we simply don't inline.
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 2>(
                    shl::<_, 39>(
                        shl_shared_function_info_ref(
                            shl::<_, 7>(
                                shl_shared_function_info_ref(
                                    shl::<_, 14>(t, Ptr::new(rt::literal(b"Not inlining \0"))),
                                    shared_info.deref(),
                                ),
                                Ptr::new(rt::literal(b" into \0")),
                            ),
                            outer_shared_info,
                        ),
                        Ptr::new(rt::literal(b" because source positions are missing.\0")),
                    ),
                    Ptr::new(rt::literal(b"\n\0")),
                );
            }
            return Reducer::no_change();
        }
        // Determine the target's feedback vector and its context.
        let mut context = Ptr::<Node>::null();
        let feedback_cell = self.determine_call_context(node, context.p());
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 2>(
                shl_4::<_, Ptr<i8>, _>(
                    shl_shared_function_info_ref(
                        shl::<_, 7>(
                            shl_shared_function_info_ref(
                                shl::<_, 10>(t, Ptr::new(rt::literal(b"Inlining \0"))),
                                shared_info.deref(),
                            ),
                            Ptr::new(rt::literal(b" into \0")),
                        ),
                        outer_shared_info,
                    ),
                    if !exception_target.is_null() { c" (inside try-block)".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                ),
                Ptr::new(rt::literal(b"\n\0")),
            );
        }
        // ----------------------------------------------------------------
        // After this point, we've made a decision to inline this function.
        // We shall not bailout from inlining if we got here.

        let bytecode_array = Ptr::to(&mut shared_info.arrow()).arrow().get_bytecode_array(self.broker());
        // Remember that we inlined this function.
        let inlining_id = self.info.add_inlined_function(
            Ptr::to(&mut shared_info.arrow()).arrow().object(),
            bytecode_array.object(),
            self.source_positions.get_source_position(node),
        );
        if V8_FLAGS.profile_guided_optimization.to_value()
            && feedback_cell.feedback_vector(self.broker()).has_value()
            && feedback_cell
                .feedback_vector(self.broker())
                .value()
                .object()
                .invocation_count_before_stable_with_relaxed_load_tag(RELAXED_LOAD) as i32
                > V8_FLAGS.invocation_count_for_early_optimization.to_value()
        {
            self.info.set_could_not_inline_all_candidates();
        }
        // Create the subgraph for the inlinee.
        let start_node: Ptr<Node>;
        let end: Ptr<Node>;
        {
            // Run the BytecodeGraphBuilder to create the subgraph.
            let _scope = rt::scoped(SubgraphScope::new(self.graph()));
            let flags =
                BytecodeGraphBuilderFlags::from_flag(bytecode_graph_builder_flag::SKIP_FIRST_STACK_AND_TIERUP_CHECK);
            if self.info.analyze_environment_liveness() {
                flags.bitor_assign(bytecode_graph_builder_flag::ANALYZE_ENVIRONMENT_LIVENESS);
            }
            if self.info.bailout_on_uninitialized() {
                flags.bitor_assign(bytecode_graph_builder_flag::BAILOUT_ON_UNINITIALIZED);
            }
            let frequency = *call.frequency();
            build_graph_from_bytecode(
                self.broker(),
                self.zone(),
                shared_info.deref(),
                bytecode_array,
                feedback_cell,
                BytecodeOffset::none(),
                self.jsgraph(),
                frequency.p(),
                self.source_positions,
                self.node_origins,
                inlining_id,
                self.info.code_kind(),
                flags,
                self.info.tick_counter(),
                Ptr::to(&mut ObserveNodeInfo::new()),
            );
            // Extract the inlinee start/end nodes.
            start_node = self.graph().start();
            end = self.graph().end();
        }
        let start = StartNode::new(start_node);
        // If we are inlining into a surrounding exception handler, we collect all
        // potentially throwing nodes within the inlinee that are not handled locally
        // by the inlinee itself. They are later wired into the surrounding handler.
        let uncaught_subcalls = NodeVector::new(self.local_zone);
        if !exception_target.is_null() {
            // Find all uncaught 'calls' in the inlinee.
            rt::local!(inlined_nodes = AllNodes::construct_with_end(self.local_zone, end, self.graph(), true));
            for subnode in rt::values(inlined_nodes.reachable.begin_mut(), inlined_nodes.reachable.end_mut()) {
                // Every possibly throwing node should get {if_success} and {if_exception}
                // projections, unless there already is local exception handling.
                if subnode.op().has_property(OperatorProperty::NoThrow) {
                    continue;
                }
                if !NodeProperties::is_exceptional_call(subnode, Ptr::null()) {
                    rt::dcheck!(2 == subnode.op().control_output_count());
                    uncaught_subcalls.push_back_copy(subnode.p());
                }
            }
        }
        let mut frame_state = call.frame_state();
        let mut new_target = self.jsgraph().undefined_constant().to_node_ptr();
        // Inline {JSConstruct} requires some additional magic.
        if matches!(node.opcode(), IrOpcodeValue::JSConstruct) {
            let n = JSConstructNode::new(node);
            new_target = n.new_target().to_node_ptr();
            // Insert nodes around the call that model the behavior required for a
            // constructor dispatch (allocate implicit receiver and check return value).
            // This models the behavior usually accomplished by our {JSConstructStub}.
            // Note that the context has to be the callers context (input to call node).
            // Also note that by splitting off the {JSCreate} piece of the constructor
            // call, we create an observable deoptimization point after the receiver
            // instantiation but before the invocation (i.e. inside {JSConstructStub}
            // where execution continues at {construct_stub_create_deopt_pc_offset}).
            let mut receiver = self.jsgraph().tdz_hole_constant().to_node_ptr(); // Implicit receiver.
            let caller_context = NodeProperties::get_context_input(node);
            if needs_implicit_receiver(shared_info.deref()) {
                let effect = n.base.base.effect();
                let control = n.base.base.control();
                let m = HeapObjectMatcher::new(new_target);
                let frame_state_inside: Ptr<Node> = if m.has_resolved_value() && m.ref_(self.broker()).is_js_function()
                {
                    // If {new_target} is a JSFunction, then we cannot deopt in the
                    // new_object call. Therefore we do not need the artificial frame state.
                    frame_state.to_node_ptr()
                } else {
                    self.create_artificial_frame_state(
                        node,
                        frame_state,
                        n.argument_count(),
                        FrameStateType::ConstructCreateStub,
                        shared_info.deref(),
                        OptionalBytecodeArrayRef::from_ref_bytecode_array_ref(bytecode_array),
                        caller_context,
                        Ptr::null(),
                    )
                    .to_node_ptr()
                };
                let create = self.graph().new_node_node_node_node(
                    self.javascript().create(),
                    call.target(),
                    new_target,
                    caller_context,
                    frame_state_inside,
                    effect,
                    control,
                );
                uncaught_subcalls.push_back_copy(create.p()); // Adds {if_success} & {if_exception}.
                NodeProperties::replace_control_input(node, create, 0);
                NodeProperties::replace_effect_input(node, create, 0);
                // Placeholder to hold {node}'s value dependencies while {node} is
                // replaced.
                let dummy = self.graph().new_node_2(self.common().dead());
                NodeProperties::replace_uses(node, dummy, node, node, node);
                // Insert a check of the return value to determine whether the return
                // value or the implicit receiver should be selected as a result of the
                // call.
                let check = self.graph().new_node_with_node(self.simplified().object_is_receiver(), node);
                let result = self.graph().new_node_with_3_nodes(
                    self.common().select(MachineRepresentation::Tagged, BranchHint::None, BranchSemantics::Unspecified),
                    check,
                    node,
                    create,
                );
                receiver = create; // The implicit receiver.
                self.replace_with_value(dummy, result, Ptr::null(), Ptr::null());
            } else if is_derived_constructor(Ptr::to(&mut shared_info.arrow()).arrow().kind()) {
                let node_success = NodeProperties::find_successful_control_projection(node);
                let is_receiver = self.graph().new_node_with_node(self.simplified().object_is_receiver(), node);
                let branch_is_receiver = self.graph().new_node_with_2_nodes(
                    self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                    is_receiver,
                    node_success,
                );
                let branch_is_receiver_true =
                    self.graph().new_node_with_node(self.common().if_true(), branch_is_receiver);
                let mut branch_is_receiver_false =
                    self.graph().new_node_with_node(self.common().if_false(), branch_is_receiver);
                branch_is_receiver_false = self.graph().new_node_with_4_nodes(
                    self.javascript().call_runtime(FunctionId::ThrowConstructorReturnedNonObject),
                    caller_context,
                    NodeProperties::get_frame_state_input(node),
                    node,
                    branch_is_receiver_false,
                );
                uncaught_subcalls.push_back_copy(branch_is_receiver_false.p());
                branch_is_receiver_false = self.graph().new_node_with_2_nodes(
                    self.common().throw(),
                    branch_is_receiver_false,
                    branch_is_receiver_false,
                );
                self.merge_control_to_end(self.graph(), self.common(), branch_is_receiver_false);
                self.replace_with_value(node_success, node_success, node_success, branch_is_receiver_true);
                // Fix input destroyed by the above {replace_with_value} call.
                NodeProperties::replace_control_input(branch_is_receiver, node_success, 0);
            }
            node.replace_input(JSCallNode::receiver_index(), receiver);
            // Insert a construct stub frame into the chain of frame states. This will
            // reconstruct the proper frame when deoptimizing within the constructor.
            frame_state = self.create_artificial_frame_state(
                node,
                frame_state,
                0,
                FrameStateType::ConstructInvokeStub,
                shared_info.deref(),
                OptionalBytecodeArrayRef::from_ref_bytecode_array_ref(bytecode_array),
                caller_context,
                Ptr::null(),
            );
        }
        // Insert a JSConvertReceiver node for sloppy callees. Note that the context
        // passed into this node has to be the callees context (loaded above).
        if matches!(node.opcode(), IrOpcodeValue::JSCall)
            && is_sloppy(Ptr::to(&mut shared_info.arrow()).arrow().language_mode())
            && !Ptr::to(&mut shared_info.arrow()).arrow().native()
        {
            let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
            if NodeProperties::can_be_primitive(self.broker(), call.receiver(), effect) {
                let p = call_parameters_of(node.op());
                let global_proxy = self.jsgraph().constant_no_hole_object_ref(
                    self.broker().target_native_context().global_proxy_object(self.broker()).base.base.base.base,
                    self.broker(),
                );
                let mut receiver = effect.assign(self.graph().new_node_node_node_effect_3(
                    self.simplified().convert_receiver(p.convert_mode()),
                    call.receiver(),
                    self.jsgraph().constant_no_hole_object_ref(
                        self.broker().target_native_context().base.base.base,
                        self.broker(),
                    ),
                    global_proxy,
                    effect,
                    start,
                ));
                NodeProperties::replace_value_input(node, receiver, JSCallNode::receiver_index());
                NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
            }
        }
        // Insert inlined extra arguments if required. The callees formal parameter
        // count have to match the number of arguments passed to the call.
        let parameter_count = bytecode_array.parameter_count_without_receiver() as i32;
        // DCHECK_EQ(parameter_count, shared_info ->internal_formal_parameter_count_without_receiver_deprecated());
        // DCHECK_EQ(parameter_count, start.FormalParameterCountWithoutReceiver());
        if call.argument_count() != parameter_count {
            frame_state = self.create_artificial_frame_state(
                node,
                frame_state,
                call.argument_count(),
                FrameStateType::InlinedExtraArguments,
                shared_info.deref(),
                OptionalBytecodeArrayRef::from_ref_bytecode_array_ref(bytecode_array),
                Ptr::null(),
                Ptr::null(),
            );
        }
        self.inline_call(
            node,
            new_target,
            context,
            frame_state.to_node_ptr(),
            start,
            end,
            exception_target,
            uncaught_subcalls.p(),
            call.argument_count(),
        )
    }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn javascript(&self) -> Ptr<JSOperatorBuilder> { self.jsgraph().javascript() }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }
}
