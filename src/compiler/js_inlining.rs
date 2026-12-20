// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-inlining.cc, src/compiler/js-inlining.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_ref_T_570_0a0c1, op_shl_StdoutStream_f868, op_shl_StdoutStream_i32_0,
    op_shl_StdoutStream_string_0, op_shl_i8_array_ref, op_shl_i8_ptr_ref,
};
use crate::lib::__vector::vector::{vector_InlinedFunctionHolder, vector_WasmFunction};
use crate::lib::string::basic_string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::machine_type::machine_representation;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{branch_hint, is_sloppy, kMaxUInt16, kRelaxedLoad};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::bytecode_graph_builder::{BuildGraphFromBytecode, bytecode_graph_builder_flag};
use crate::src::compiler::common_operator::{
    CallDescriptorOf, CommonOperatorBuilder, FrameState, ParameterIndexOf, SparseInputMask, StartNode, branch_semantics,
};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame_states::{
    CreateJSWasmCallBuiltinContinuationFrameState, FrameStateType, OutputFrameStateCombine, frame_state_type,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    BytecodeArrayRef, FeedbackCellRef, FeedbackVectorRef, JSFunctionRef, NativeContextRef, ObjectRef, OptionalRef,
    OptionalRef_ArrowOperatorHelper, SharedFunctionInfoRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_FeedbackCell, MakeRef_SharedFunctionInfo};
use crate::src::compiler::js_operator::{
    CallFrequency, CallParameters, CallParametersOf, ConstructParameters, JSCallNodeBase, JSCallOrConstructNode,
    JSConstructNodeBase, JSCreateClosureNode, JSOperatorBuilder, JSWasmCallNode, JSWasmCallParameters,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Edge, Effect, Node, Node_Inputs_const_iterator, Node_UseEdges_iterator};
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher_Handle_HeapObject_25};
use crate::src::compiler::node_observer::ObserveNodeInfo;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{FeedbackCellOf, FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::{TFGraph, TFGraph_SubgraphScope};
use crate::src::compiler::turboshaft::utils::turboshaft_any_of_2aecf;
use crate::src::compiler::wasm_compiler::{BuildInlinedJSToWasmWrapper, TryWasmInlining};
use crate::src::copies::base::logging::CmpEQImpl_Inlineability_d30f;
use crate::src::copies::lib::tuple::__tuple_impl_960a;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::function_kind::{IsClassConstructor, IsConstructable, IsDerivedConstructor};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfo_Inlineability};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::runtime::runtime::Runtime;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::string_builder::StringBuilder;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::{WasmImportData, WasmInternalFunction, WasmTrustedInstanceData};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

/// This is just to avoid some corner cases, especially since we allow recursive
/// inlining.
pub const kMaxDepthForInlining: i32 = 50;

/// Provides convenience accessors for the common layout of nodes having either
/// the {JSCall} or the {JSConstruct} operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallAccessor {
    pub call_: *mut Node,
}

impl JSCallAccessor {
    #[inline]
    pub unsafe fn new(call: *mut Node) -> Self { Self { call_: call } }

    #[inline]
    pub unsafe fn target(self) -> *mut Node { Node::InputAt(self.call_, JSCallOrConstructNode::TargetIndex()) }

    #[inline]
    pub unsafe fn receiver(self) -> *mut Node {
        JSCallNodeBase::<997>::receiver(&JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(self.call_)).to_Node_ptr()
    }

    #[inline]
    pub unsafe fn frame_state(self) -> FrameState { FrameState::new(NodeProperties::GetFrameStateInput(self.call_)) }

    #[inline]
    pub unsafe fn argument_count(self) -> i32 {
        if Node::opcode(self.call_) == IrOpcode::kJSCall {
            JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(
                &JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(self.call_),
            )
        } else {
            JSConstructNodeBase::<1004>::compiler_ArgumentCount_const_394ce(
                &JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(self.call_),
            )
        }
    }

    #[inline]
    pub unsafe fn frequency(self) -> *const CallFrequency {
        if Node::opcode(self.call_) == IrOpcode::kJSCall {
            CallParameters::frequency(JSCallNodeBase::<997>::Parameters(
                &JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(self.call_),
            ))
        } else {
            ConstructParameters::frequency(JSConstructNodeBase::<1004>::Parameters(
                &JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(self.call_),
            ))
        }
    }
}

impl JSInliner {
    pub unsafe fn InlineJSWasmCall(
        this: *mut Self,
        call: *mut Node,
        new_target: *mut Node,
        context: *mut Node,
        frame_state: *mut Node,
        start: StartNode,
        end: *mut Node,
        exception_target: *mut Node,
        uncaught_subcalls: *const ZoneVector<*mut Node>,
    ) -> Reduction {
        let n = JSWasmCallNode::new(call);
        Self::InlineCall(
            this,
            call,
            new_target,
            context,
            frame_state,
            start,
            end,
            exception_target,
            uncaught_subcalls,
            JSWasmCallParameters::arity_without_implicit_args(JSWasmCallNode::Parameters(&raw const n)),
        )
    }

    pub unsafe fn InlineCall(
        this: *mut Self,
        call: *mut Node,
        new_target: *mut Node,
        context: *mut Node,
        frame_state: *mut Node,
        start: StartNode,
        end: *mut Node,
        exception_target: *mut Node,
        uncaught_subcalls: *const ZoneVector<*mut Node>,
        argument_count: i32,
    ) -> Reduction {
        // The scheduler is smart enough to place our code; we just ensure {control}
        // becomes the control input of the start of the inlinee, and {effect} becomes
        // the effect input of the start of the inlinee.
        let control = NodeProperties::GetControlInput(call, 0);
        let effect = NodeProperties::GetEffectInput(call, 0);
        let inlinee_new_target_index = start.NewTargetOutputIndex();
        let inlinee_arity_index = start.ArgCountOutputIndex();
        let inlinee_context_index = start.ContextOutputIndex();
        // {inliner_inputs} counts the target, receiver/new_target, and arguments; but
        // not feedback vector, context, effect or control.
        let inliner_inputs = argument_count
            .wrapping_add(JSCallOrConstructNode::kExtraInputCount)
            .wrapping_sub(JSCallOrConstructNode::kFeedbackVectorInputCount);
        // Iterate over all uses of the start node.
        let range_1 = Node::use_edges(start.base.base.op_arrow());
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let mut edge = begin_1.op_deref();
            let use_ = edge.from();
            match Node::opcode(use_) {
                IrOpcode::kParameter => {
                    let index: i32 = 1i32.wrapping_add(ParameterIndexOf(Node::op(use_)));
                    if index < inliner_inputs && index < inlinee_new_target_index {
                        // There is an input from the call, and the index is a value
                        // projection but not the context, so rewire the input.
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(
                            this as *mut AdvancedReducer,
                            use_,
                            Node::InputAt(call, index),
                        );
                    } else if index == inlinee_new_target_index {
                        // The projection is requesting the new target value.
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, use_, new_target);
                    } else if index == inlinee_arity_index {
                        // The projection is requesting the number of arguments.
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(
                            this as *mut AdvancedReducer,
                            use_,
                            JSGraph::ConstantNoHole(Self::jsgraph(this), argument_count as f64),
                        );
                    } else if index == inlinee_context_index {
                        // The projection is requesting the inlinee function context.
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, use_, context);
                    } else {
                        // Using the dispatch handle here isn't currently supported.
                        // Call has fewer arguments than required, fill with undefined.
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(
                            this as *mut AdvancedReducer,
                            use_,
                            JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
                        );
                    }
                }
                _ => {
                    if NodeProperties::IsEffectEdge(edge) {
                        Edge::UpdateTo(&raw mut edge, effect);
                    } else if NodeProperties::IsControlEdge(edge) {
                        Edge::UpdateTo(&raw mut edge, control);
                    } else if NodeProperties::IsFrameStateEdge(edge) {
                        Edge::UpdateTo(&raw mut edge, frame_state);
                    } else {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        if !exception_target.is_null() {
            // Link uncaught calls in the inlinee to {exception_target}
            let subcall_count = ZoneVector::<*mut Node>::size(uncaught_subcalls) as i32;
            if subcall_count > 0 {
                if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                    {
                        rt::temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_i8_array_ref::<StdoutStream, 42>(
                                op_shl_i8_array_ref::<StdoutStream, 41>(
                                    op_shl_StdoutStream_i32_0(
                                        op_shl_i8_array_ref::<StdoutStream, 18>(
                                            t_1.live(),
                                            c"Inlinee contains ".as_ptr() as *const [i8; 18],
                                        ),
                                        subcall_count,
                                    ),
                                    c" calls without local exception handler; ".as_ptr() as *const [i8; 41],
                                ),
                                c"linking to surrounding exception handler.".as_ptr() as *const [i8; 42],
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        );
                    }
                }
            }
            let mut on_exception_nodes = ZoneVector::<*mut Node>::new((*this).local_zone_);
            for subcall in rt::values(
                ZoneVector::<*mut Node>::begin_const(uncaught_subcalls),
                ZoneVector::<*mut Node>::end_const(uncaught_subcalls),
            ) {
                let on_success = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfSuccess(Self::common(this)),
                    subcall,
                );
                NodeProperties::ReplaceUses(subcall, subcall, subcall, on_success, std::ptr::null_mut::<Node>());
                NodeProperties::ReplaceControlInput(on_success, subcall, 0);
                let on_exception = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::IfException(Self::common(this)),
                    subcall,
                    subcall,
                );
                ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                    &raw mut on_exception_nodes,
                    &raw const on_exception,
                );
            }
            if subcall_count > 0 {
                let control_output = TFGraph::NewNode_i32(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), subcall_count),
                    subcall_count,
                    ZoneVector::<*mut Node>::front(&raw mut on_exception_nodes),
                    false,
                );
                let mut values_effects = ZoneVector::<*mut Node>::new((*this).local_zone_);
                ZoneVector::<*mut Node>::internal_op_assign_T_fa537(
                    &raw mut values_effects,
                    &raw const on_exception_nodes,
                );
                ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut values_effects, &raw const control_output);
                let value_output = TFGraph::NewNode_i32(
                    Self::graph(this),
                    CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, subcall_count),
                    subcall_count.wrapping_add(1),
                    ZoneVector::<*mut Node>::front(&raw mut values_effects),
                    false,
                );
                let effect_output = TFGraph::NewNode_i32(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), subcall_count),
                    subcall_count.wrapping_add(1),
                    ZoneVector::<*mut Node>::front(&raw mut values_effects),
                    false,
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    exception_target,
                    value_output,
                    effect_output,
                    control_output,
                );
            } else {
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    exception_target,
                    exception_target,
                    exception_target,
                    MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph),
                );
            }
        }
        let mut values = ZoneVector::<*mut Node>::new((*this).local_zone_);
        let mut effects = ZoneVector::<*mut Node>::new((*this).local_zone_);
        let mut controls = ZoneVector::<*mut Node>::new((*this).local_zone_);
        let range_3 = Node::inputs(end);
        let mut begin_3 = range_3.begin();
        let end_3 = range_3.end();
        while begin_3.op_ne(end_3) {
            let input = begin_3.op_deref();
            match Node::opcode(input) {
                IrOpcode::kReturn => {
                    ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                        &raw mut values,
                        &mut NodeProperties::GetValueInput(input, 1),
                    );
                    ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                        &raw mut effects,
                        &mut NodeProperties::GetEffectInput(input, 0),
                    );
                    ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                        &raw mut controls,
                        &mut NodeProperties::GetControlInput(input, 0),
                    );
                }
                IrOpcode::kDeoptimize | IrOpcode::kTerminate | IrOpcode::kThrow => {
                    AdvancedReducer::MergeControlToEnd(
                        this as *mut AdvancedReducer,
                        Self::graph(this),
                        Self::common(this),
                        input,
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            Node_Inputs_const_iterator::op_inc(&raw mut begin_3);
        }
        // Depending on whether the inlinee produces a value, we either replace value
        // uses with said value or kill value uses if no value can be returned.
        if !ZoneVector::<*mut Node>::empty(&raw const values) {
            let input_count = ZoneVector::<*mut Node>::size(&raw const controls) as i32;
            let control_output = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), input_count),
                input_count,
                ZoneVector::<*mut Node>::front(&raw mut controls),
                false,
            );
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut values, &raw const control_output);
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const control_output);
            let value_output = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, input_count),
                ZoneVector::<*mut Node>::size(&raw const values) as i32,
                ZoneVector::<*mut Node>::front(&raw mut values),
                false,
            );
            let effect_output = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), input_count),
                ZoneVector::<*mut Node>::size(&raw const effects) as i32,
                ZoneVector::<*mut Node>::front(&raw mut effects),
                false,
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                call,
                value_output,
                effect_output,
                control_output,
            );
            Reducer::Changed(value_output)
        } else {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                call,
                MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph),
                MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph),
                MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph),
            );
            Reducer::Changed(call)
        }
    }

    /// TODO(victorgomes): This function is used to create 3 *quite* different
    /// artificial frame states, we should perhaps split it into three different
    /// functions.
    pub unsafe fn CreateArtificialFrameState(
        this: *mut Self,
        node: *mut Node,
        outer_frame_state: FrameState,
        argument_count: i32,
        frame_state_type: FrameStateType,
        shared: SharedFunctionInfoRef,
        maybe_bytecode_array: OptionalRef<BytecodeArrayRef>,
        mut context: *mut Node,
        mut callee: *mut Node,
    ) -> FrameState {
        let argument_count_with_receiver =
            argument_count.wrapping_add(JSCallOrConstructNode::kReceiverOrNewTargetInputCount);
        let _cmp = CmpLEImpl_i32_i32(argument_count_with_receiver, kMaxUInt16);
        rt::check!(_cmp, V8_Fatal, c"argument_count_with_receiver <= kMaxUInt16");
        let mut bytecode_array_handle = Handle::<BytecodeArray>::new();
        if maybe_bytecode_array.has_value() {
            bytecode_array_handle =
                BytecodeArrayRef::object(OptionalRef_ArrowOperatorHelper::<BytecodeArrayRef>::op_arrow(
                    &mut maybe_bytecode_array.compiler_op_arrow_const_2886b(),
                ));
        }
        let state_info = CommonOperatorBuilder::CreateFrameStateFunctionInfo(
            Self::common(this),
            frame_state_type,
            argument_count_with_receiver as u16,
            0,
            0,
            SharedFunctionInfoRef::object(&raw const shared),
            bytecode_array_handle,
        );
        let op = CommonOperatorBuilder::FrameState(
            Self::common(this),
            BytecodeOffset::None_(),
            OutputFrameStateCombine::Ignore(),
            state_info,
        );
        let op0 = CommonOperatorBuilder::StateValues(Self::common(this), 0, SparseInputMask::Dense());
        let node0 = TFGraph::NewNode(Self::graph(this), op0);
        let skip_params = frame_state_type == frame_state_type::kWasmInlinedIntoJS;
        let params_node: *mut Node = if skip_params {
            // For wasm inlined into JS the frame state doesn't need to be used for
            // deopts. Also, due to different calling conventions, there isn't a
            // receiver at input 1. We still need to store an undefined node here as the
            // code requires this state values to have at least 1 entry.
            // TODO(mliedtke): Can we clean up the FrameState handling, so that wasm
            // inline FrameStates are closer to JS FrameStates without affecting
            // performance?
            let op_param = CommonOperatorBuilder::StateValues(Self::common(this), 1, SparseInputMask::Dense());
            TFGraph::NewNode_Operator_ptr_T_70::<Undefined>(
                Self::graph(this),
                op_param,
                JSGraph::UndefinedConstant(Self::jsgraph(this)),
            )
        } else {
            let mut params = ZoneVector::<*mut Node>::new((*this).local_zone_);
            ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                &raw mut params,
                &mut Node::InputAt(node, JSCallOrConstructNode::ReceiverOrNewTargetIndex()),
            );
            for i in 0..argument_count {
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                    &raw mut params,
                    &mut Node::InputAt(node, JSCallOrConstructNode::ArgumentIndex(i)),
                );
            }
            let op_param = CommonOperatorBuilder::StateValues(
                Self::common(this),
                ZoneVector::<*mut Node>::size(&raw const params) as i32,
                SparseInputMask::Dense(),
            );
            TFGraph::NewNode_i32(
                Self::graph(this),
                op_param,
                ZoneVector::<*mut Node>::size(&raw const params) as i32,
                ZoneVector::<*mut Node>::front(&raw mut params),
                false,
            )
        };
        if context.is_null() {
            context = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        }
        if callee.is_null() {
            callee = Node::InputAt(node, JSCallOrConstructNode::TargetIndex());
        }
        FrameState::new(TFGraph::NewNode_Node_ptr_1e7f(
            Self::graph(this),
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

pub unsafe fn NeedsImplicitReceiver(shared_info: SharedFunctionInfoRef) -> bool {
    !SharedFunctionInfoRef::construct_as_builtin(&raw const shared_info)
        && !IsDerivedConstructor(SharedFunctionInfoRef::kind(&raw const shared_info))
}

impl JSInliner {
    /// Determines whether the call target of the given call {node} is statically
    /// known and can be used as an inlining candidate. The {SharedFunctionInfo} of
    /// the call target is provided (the exact closure might be unknown).
    pub unsafe fn DetermineCallTarget(this: *mut Self, node: *mut Node) -> OptionalRef<SharedFunctionInfoRef> {
        let target = Node::InputAt(node, JSCallOrConstructNode::TargetIndex());
        let match_ = HeapObjectMatcher::new(target);
        // This reducer can handle both normal function calls as well a constructor
        // calls whenever the target is a constant function object, as follows:
        //  - JSCall(target:constant, receiver, args..., vector)
        //  - JSConstruct(target:constant, new.target, args..., vector)
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const match_.base)
            && ObjectRef::IsJSFunction(&HeapObjectMatcher::Ref(&raw const match_, Self::broker(this)).base)
        {
            let function = ObjectRef::AsJSFunction(&HeapObjectMatcher::Ref(&raw const match_, Self::broker(this)).base);
            // The function might have not been called yet.
            if !JSFunctionRef::feedback_vector(&raw const function, Self::broker(this)).has_value() {
                return OptionalRef::<SharedFunctionInfoRef>::new_nullopt_t(nullopt);
            }
            // Disallow cross native-context inlining for now. This means that all parts
            // of the resulting code will operate on the same global object. This also
            // prevents cross context leaks, where we could inline functions from a
            // different context and hold on to that context (and closure) from the code
            // object.
            // TODO(turbofan): We might want to revisit this restriction later when we
            // have a need for this, and we know how to model different native contexts
            // in the same graph in a compositional way.
            if !ObjectRef::equals(
                &JSFunctionRef::native_context(&raw const function, Self::broker(this)).base.base.base,
                JSHeapBroker::target_native_context(Self::broker(this)).base.base.base,
            ) {
                return OptionalRef::<SharedFunctionInfoRef>::new_nullopt_t(nullopt);
            }
            return OptionalRef::<SharedFunctionInfoRef>::new_SharedFunctionInfoRef(JSFunctionRef::shared(
                &raw const function,
                Self::broker(this),
            ));
        }
        // This reducer can also handle calls where the target is statically known to
        // be the result of a closure instantiation operation, as follows:
        //  - JSCall(JSCreateClosure[shared](context), receiver, args..., vector)
        //  - JSConstruct(JSCreateClosure[shared](context),
        //                new.target, args..., vector)
        if match_.base.base.IsJSCreateClosure() {
            let n = JSCreateClosureNode::new(target);
            let cell = JSCreateClosureNode::GetFeedbackCellRefChecked(&raw const n, Self::broker(this));
            return FeedbackCellRef::shared_function_info(&raw const cell, Self::broker(this));
        } else if match_.base.base.IsCheckClosure() {
            let cell = MakeRef_FeedbackCell(Self::broker(this), FeedbackCellOf(match_.base.base.op()));
            return FeedbackCellRef::shared_function_info(&raw const cell, Self::broker(this));
        }
        OptionalRef::<SharedFunctionInfoRef>::new_nullopt_t(nullopt)
    }

    /// Determines statically known information about the call target (assuming that
    /// the call target is known according to {DetermineCallTarget} above). The
    /// following static information is provided:
    ///  - context         : The context (as SSA value) bound by the call target.
    ///  - feedback_vector : The target is guaranteed to use this feedback vector.
    pub unsafe fn DetermineCallContext(
        this: *mut Self,
        node: *mut Node,
        context_out: *mut *mut Node,
    ) -> FeedbackCellRef {
        let target = Node::InputAt(node, JSCallOrConstructNode::TargetIndex());
        let match_ = HeapObjectMatcher::new(target);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const match_.base)
            && ObjectRef::IsJSFunction(&HeapObjectMatcher::Ref(&raw const match_, Self::broker(this)).base)
        {
            let function = ObjectRef::AsJSFunction(&HeapObjectMatcher::Ref(&raw const match_, Self::broker(this)).base);
            // This was already ensured by DetermineCallTarget
            rt::check!(
                JSFunctionRef::feedback_vector(&raw const function, Self::broker(this)).has_value(),
                V8_Fatal,
                c"function.feedback_vector(broker()).has_value()"
            );
            // The inlinee specializes to the context from the JSFunction object.
            *context_out = JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSFunctionRef::context(&raw const function, Self::broker(this)).base.base,
                Self::broker(this),
            );
            return JSFunctionRef::raw_feedback_cell(&raw const function, Self::broker(this));
        }
        if match_.base.base.IsJSCreateClosure() {
            // Load the feedback vector of the target by looking up its vector cell at
            // the instantiation site (we only decide to inline if it's populated).
            let n = JSCreateClosureNode::new(target);
            let cell = JSCreateClosureNode::GetFeedbackCellRefChecked(&raw const n, Self::broker(this));
            // The inlinee uses the locally provided context at instantiation.
            *context_out = NodeProperties::GetContextInput(match_.base.base.node());
            return cell;
        } else if match_.base.base.IsCheckClosure() {
            let cell = MakeRef_FeedbackCell(Self::broker(this), FeedbackCellOf(match_.base.base.op()));
            let mut effect = NodeProperties::GetEffectInput(node, 0);
            let control = NodeProperties::GetControlInput(node, 0);
            {
                let mut t_1 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_1 = AccessBuilder::ForJSFunctionContext();
                        &raw const t_1
                    }),
                    match_.base.base.node(),
                    effect,
                    control,
                );
                *context_out = effect;
            }
            NodeProperties::ReplaceEffectInput(node, effect, 0);
            return cell;
        }
        // Must succeed.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn TryWasmInlining(this: *mut Self, call_node: *const JSWasmCallNode) -> JSInliner_WasmInlineResult {
        let wasm_call_params = JSWasmCallNode::Parameters(call_node);
        let native_module = JSWasmCallParameters::native_module(wasm_call_params);
        let fct_index = JSWasmCallParameters::function_index(wasm_call_params);
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::ctor(t_1.p());
                op_shl_i8_array_ref::<StdoutStream, 2>(
                    op_shl_i8_array_ref::<StdoutStream, 14>(
                        __Cr_op_shl_StdoutStream_ref_T_570_0a0c1::<NativeModule>(
                            op_shl_i8_array_ref::<StdoutStream, 12>(
                                op_shl_StdoutStream_string_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_i32_0(
                                            op_shl_i8_array_ref::<StdoutStream, 28>(
                                                t_1.live(),
                                                c"Considering Wasm function [".as_ptr() as *const [i8; 28],
                                            ),
                                            fct_index,
                                        ),
                                        c"] ".as_ptr() as *const [i8; 3],
                                    ),
                                    {
                                        Self::WasmFunctionNameForTrace(t_2.p(), native_module, fct_index);
                                        t_2.live()
                                    },
                                ),
                                c" of module ".as_ptr() as *const [i8; 12],
                            ),
                            JSWasmCallParameters::native_module(wasm_call_params),
                        ),
                        c" for inlining".as_ptr() as *const [i8; 14],
                    ),
                    c"\n".as_ptr() as *const [i8; 2],
                );
            }
        }
        if native_module as *const NativeModule != (*this).wasm_native_module_ {
            // Inlining of multiple wasm modules into the same JS function is not
            // supported.
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t_3, StdoutStream);
                    StdoutStream::ctor(t_3.p());
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_i8_array_ref::<StdoutStream, 65>(
                            t_3.live(),
                            c"- not inlining: another wasm module is already used for inlining".as_ptr()
                                as *const [i8; 65],
                        ),
                        c"\n".as_ptr() as *const [i8; 2],
                    );
                }
            }
            return JSInliner_WasmInlineResult {
                can_inline_body: false,
                body_start: std::ptr::null_mut::<Node>(),
                body_end: std::ptr::null_mut::<Node>(),
            };
        }
        if NodeProperties::IsExceptionalCall(
            (*call_node).base.base.base.to_Node_ptr(),
            std::ptr::null_mut::<*mut Node>(),
        ) {
            // TODO(14034): It would be useful to also support inlining of wasm
            // functions if they are surrounded by a try block which requires further
            // work, so that the wasm trap gets forwarded to the corresponding catch
            // block.
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t_4, StdoutStream);
                    StdoutStream::ctor(t_4.p());
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_i8_array_ref::<StdoutStream, 62>(
                            t_4.live(),
                            c"- not inlining: wasm inlining into try catch is not supported".as_ptr()
                                as *const [i8; 62],
                        ),
                        c"\n".as_ptr() as *const [i8; 2],
                    );
                }
            }
            return JSInliner_WasmInlineResult {
                can_inline_body: false,
                body_start: std::ptr::null_mut::<Node>(),
                body_end: std::ptr::null_mut::<Node>(),
            };
        }
        let _graph_scope = rt::scoped(TFGraph_SubgraphScope::new(Self::graph(this)));
        let call_pos = SourcePositionTable::GetSourcePosition_Node_ptr(
            (*this).source_positions_,
            (*call_node).base.base.base.to_Node_ptr(),
        );
        // Calculate hypothetical inlining id, so if we can't inline, we do not add
        // the wasm function to the list of inlined functions.
        let inlining_id =
            vector_InlinedFunctionHolder::size(OptimizedCompilationInfo::inlined_functions((*this).info_)) as i32;
        let can_inline_body = TryWasmInlining(
            fct_index,
            native_module,
            inlining_id,
            Self::jsgraph(this) as *mut MachineGraph,
            (*this).source_positions_,
        );
        if can_inline_body {
            let actual_id = OptimizedCompilationInfo::AddInlinedFunction(
                (*this).info_,
                SharedFunctionInfoRef::object(&JSWasmCallParameters::shared_fct_info(wasm_call_params)),
                Handle::<BytecodeArray>::new(),
                call_pos,
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(inlining_id, actual_id);
            rt::check!(_cmp, V8_Fatal, c"inlining_id == actual_id");
        }
        JSInliner_WasmInlineResult {
            can_inline_body,
            body_start: TFGraph::start(Self::graph(this)),
            body_end: TFGraph::end(Self::graph(this)),
        }
    }

    pub unsafe fn ReduceJSWasmCall(this: *mut Self, node: *mut Node) -> Reduction {
        let call_node = JSWasmCallNode::new(node);
        let wasm_call_params = JSWasmCallNode::Parameters(&raw const call_node);
        let fct_index = JSWasmCallParameters::function_index(wasm_call_params);
        let native_module = JSWasmCallParameters::native_module(wasm_call_params) as *const NativeModule;
        let module = NativeModule::module(native_module);
        let sig = TypeCanonicalizer::LookupFunctionSignature(
            GetTypeCanonicalizer(),
            WasmModule::canonical_sig_id(
                module,
                (*vector_WasmFunction::op_index_const(&raw const (*module).functions, fct_index as usize)).sig_index,
            ),
        );
        // Try "full" inlining of very simple wasm functions (mainly getters / setters
        // for wasm gc objects).
        let mut inline_result = JSInliner_WasmInlineResult::new();
        if (*this).inline_wasm_fct_if_supported_ && fct_index != -1 && !native_module.is_null() {
            inline_result = Self::TryWasmInlining(this, &raw const call_node);
        }
        // Create the subgraph for the wrapper inlinee.
        let wrapper_start_node: *mut Node;
        let wrapper_end_node: *mut Node;
        let subgraph_min_node_id: usize;
        {
            let _scope = rt::scoped(TFGraph_SubgraphScope::new(Self::graph(this)));
            TFGraph::SetEnd(Self::graph(this), std::ptr::null_mut::<Node>());
            // Create a nested frame state inside the frame state attached to the
            // call; this will ensure that lazy deoptimizations at this point will
            // still return the result of the Wasm function call.
            let continuation_frame_state = CreateJSWasmCallBuiltinContinuationFrameState(
                Self::jsgraph(this),
                call_node.base.base.context().to_Node_ptr(),
                call_node.base.base.frame_state().base.base.to_Node_ptr(),
                sig,
            )
            .base
            .base
            .to_Node_ptr();
            // All the nodes inserted by the inlined subgraph will have
            // id >= subgraph_min_node_id. We use this later to avoid wire nodes that
            // are not inserted by the inlinee but were already part of the graph to the
            // surrounding exception handler, if present.
            subgraph_min_node_id = TFGraph::NodeCount(Self::graph(this));
            let internal_function = DirectHandle::<WasmInternalFunction>::internal_new_T_674_f08ef(
                JSWasmCallParameters::internal_function(wasm_call_params),
            );
            let implicit_arg = Handle::<TrustedObject>::new_T_172::<
                internal_Union_e13b5<WasmTrustedInstanceData, WasmImportData>,
            >(JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_9c983::<
                internal_Union_e13b5<WasmTrustedInstanceData, WasmImportData>,
            >(
                Self::broker(this),
                WasmInternalFunction::implicit_arg(
                    internal_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            ));
            BuildInlinedJSToWasmWrapper(
                TFGraph::zone(Self::graph(this)),
                Self::jsgraph(this) as *mut MachineGraph,
                sig,
                Self::isolate(this),
                continuation_frame_state,
                implicit_arg,
                WasmInternalFunction::call_target(
                    internal_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            );
            // Extract the inlinee start/end nodes.
            wrapper_start_node = TFGraph::start(Self::graph(this));
            wrapper_end_node = TFGraph::end(Self::graph(this));
        }
        let start = StartNode::new(wrapper_start_node);
        let mut exception_target: *mut Node = std::ptr::null_mut::<Node>();
        NodeProperties::IsExceptionalCall(node, &raw mut exception_target);
        // If we are inlining into a surrounding exception handler, we collect all
        // potentially throwing nodes within the inlinee that are not handled locally
        // by the inlinee itself. They are later wired into the surrounding handler.
        let mut uncaught_subcalls = ZoneVector::<*mut Node>::new((*this).local_zone_);
        if !exception_target.is_null() {
            // Find all uncaught 'calls' in the inlinee.
            rt::local!(inlined_nodes, AllNodes);
            AllNodes::ctor_Node_ptr(inlined_nodes, (*this).local_zone_, wrapper_end_node, Self::graph(this), true);
            for subnode in rt::values(
                ZoneVector::<*mut Node>::begin(&raw mut (*inlined_nodes).reachable),
                ZoneVector::<*mut Node>::end(&raw mut (*inlined_nodes).reachable),
            ) {
                // Ignore nodes that are not part of the inlinee.
                if (Node::id(subnode) as usize) < subgraph_min_node_id {
                    continue;
                }
                // Every possibly throwing node should get {IfSuccess} and {IfException}
                // projections, unless there already is local exception handling.
                if Operator::HasProperty(Node::op(subnode), Operator::kNoThrow) {
                    continue;
                }
                if !NodeProperties::IsExceptionalCall(subnode, std::ptr::null_mut::<*mut Node>()) {
                    ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut uncaught_subcalls, &raw const subnode);
                }
            }
        }
        // Search in inlined nodes for call to inline wasm.
        // Note: We can only inline wasm functions of a single wasm module into any
        // given JavaScript function (due to the WasmGCLowering being dependent on
        // module-specific type indices).
        let mut wasm_fct_call: *mut Node = std::ptr::null_mut::<Node>();
        if inline_result.can_inline_body {
            rt::local!(inlined_nodes, AllNodes);
            AllNodes::ctor_Node_ptr(inlined_nodes, (*this).local_zone_, wrapper_end_node, Self::graph(this), true);
            for subnode in rt::values(
                ZoneVector::<*mut Node>::begin(&raw mut (*inlined_nodes).reachable),
                ZoneVector::<*mut Node>::end(&raw mut (*inlined_nodes).reachable),
            ) {
                // Ignore nodes that are not part of the inlinee.
                if (Node::id(subnode) as usize) < subgraph_min_node_id {
                    continue;
                }
                if Node::opcode(subnode) == IrOpcode::kCall
                    && CallDescriptor::IsAnyWasmFunctionCall(CallDescriptorOf(Node::op(subnode)))
                {
                    wasm_fct_call = subnode;
                    break;
                }
            }
        }
        let context = NodeProperties::GetContextInput(node);
        let frame_state = NodeProperties::GetFrameStateInput(node);
        let new_target = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        // Inline the wasm wrapper.
        let r = Self::InlineJSWasmCall(
            this,
            node,
            new_target,
            context,
            frame_state,
            start,
            wrapper_end_node,
            exception_target,
            &raw const uncaught_subcalls,
        );
        // Inline the wrapped wasm body if supported.
        if inline_result.can_inline_body {
            Self::InlineWasmFunction(
                this,
                wasm_fct_call,
                inline_result.body_start,
                inline_result.body_end,
                call_node.base.base.frame_state().base.base.to_Node_ptr(),
                JSWasmCallParameters::shared_fct_info(wasm_call_params),
                JSWasmCallNode::ArgumentCount(&raw const call_node),
                context,
            );
        }
        r
    }

    pub unsafe fn InlineWasmFunction(
        this: *mut Self,
        call: *mut Node,
        inlinee_start: *mut Node,
        inlinee_end: *mut Node,
        frame_state: *mut Node,
        shared_fct_info: SharedFunctionInfoRef,
        mut argument_count: i32,
        context: *mut Node,
    ) {
        // TODO(14034): This is very similar to what is done for wasm inlining inside
        // another wasm function. Can we reuse some of its code?
        // 1) Rewire function entry.
        let control = NodeProperties::GetControlInput(call, 0);
        let mut effect = NodeProperties::GetEffectInput(call, 0);
        // Add checkpoint with artificial Framestate for inlined wasm function.
        // Treat the call as having no arguments. The arguments are not needed for
        // stack trace creation and it costs runtime to save them at the checkpoint.
        argument_count = 0;
        // We do not have a proper callee JSFunction object.
        let callee = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        let frame_state_inside = Self::CreateArtificialFrameState(
            this,
            call,
            FrameState::new(frame_state),
            argument_count,
            frame_state_type::kWasmInlinedIntoJS,
            shared_fct_info,
            OptionalRef::<BytecodeArrayRef>::new(),
            context,
            callee,
        )
        .base
        .base
        .to_Node_ptr();
        let check_point = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Checkpoint(Self::common(this)),
            frame_state_inside,
            effect,
            control,
        );
        effect = check_point;
        let range_1 = Node::use_edges(inlinee_start);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let mut edge = begin_1.op_deref();
                let use_ = edge.from();
                if use_.is_null() {
                    break 'next;
                }
                match Node::opcode(use_) {
                    IrOpcode::kParameter => {
                        // Index 0 is the callee node.
                        let index: i32 = 1i32.wrapping_add(ParameterIndexOf(Node::op(use_)));
                        let arg = NodeProperties::GetValueInput(call, index);
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, use_, arg);
                    }
                    _ => {
                        if NodeProperties::IsEffectEdge(edge) {
                            Edge::UpdateTo(&raw mut edge, effect);
                        } else if NodeProperties::IsControlEdge(edge) {
                            // Projections pointing to the inlinee start are floating
                            // control. They should point to the graph's start.
                            Edge::UpdateTo(
                                &raw mut edge,
                                if Node::opcode(use_) == IrOpcode::kProjection {
                                    TFGraph::start(Self::graph(this))
                                } else {
                                    control
                                },
                            );
                        } else {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        AdvancedReducer::Revisit(this as *mut AdvancedReducer, edge.from());
                    }
                }
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        // 2) Handle all graph terminators for the callee.
        // Special case here: There is only one call terminator.
        let terminator = Node::inputs(inlinee_end).begin().op_deref();
        Node::Kill(inlinee_end);
        // 3) Rewire unhandled calls to the handler.
        // This is not supported yet resulting in exceptional calls being treated
        // as non-inlineable.
        // 4) Handle return values.
        let return_values = Node::InputCount(terminator);
        // Subtract effect, control and drop count.
        let return_count = return_values.wrapping_sub(3);
        let effect_output = Node::InputAt(terminator, return_count.wrapping_add(1));
        let control_output = Node::InputAt(terminator, return_count.wrapping_add(2));
        let range_2 = Node::use_edges(call);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.op_ne(end_2) {
            let use_edge = begin_2.op_deref();
            if NodeProperties::IsValueEdge(use_edge) {
                let use_ = use_edge.from();
                // There is at most one value edge.
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    use_,
                    if return_count == 1 {
                        Node::InputAt(terminator, 1)
                    } else {
                        JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr()
                    },
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_2);
        }
        // All value inputs are replaced by the above loop, so it is ok to use
        // Dead() as a dummy for value replacement.
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            call,
            MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph),
            effect_output,
            control_output,
        );
    }

    /// Can be used by inlining heuristics or by testing code directly, without
    /// using the above generic reducer interface of the inlining machinery.
    pub unsafe fn ReduceJSCall(this: *mut Self, node: *mut Node) -> Reduction {
        let call = JSCallAccessor::new(node);
        if Node::InputCount(node) > Code::kMaxArguments - 10 {
            // We don't attempt to inline calls with too many inputs (note that we
            // subtract this {kMaxArgumentsSafetyBuffer} so that we still have some
            // place left to add FrameState, receiver and whatever other input is
            // necessary), since a lot of things can go wrong when doing this, including
            // CreateArtificialFrameState having too many inputs, Turboshaft needing to
            // bail out because the max input count for a node in Turboshaft is lower as
            // in Turbofan, and other assumptions about max input count being broken.
            return Reducer::NoChange();
        }
        // Determine the call target.
        let shared_info = Self::DetermineCallTarget(this, node);
        if !shared_info.has_value() {
            return Reducer::NoChange();
        }
        let outer_shared_info =
            MakeRef_SharedFunctionInfo(Self::broker(this), OptimizedCompilationInfo::shared_info((*this).info_));
        let inlineability = SharedFunctionInfoRef::GetInlineability(
            OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                &mut shared_info.compiler_op_arrow_const_f554e(),
            ),
            code_kind::TURBOFAN_JS,
            Self::broker(this),
        );
        if inlineability != SharedFunctionInfo::kIsInlineable {
            // The function is no longer inlineable. The only way this can happen is if
            // the function had its optimization disabled in the meantime, e.g. because
            // another optimization job failed too often.
            let _cmp = CmpEQImpl_Inlineability_d30f(
                inlineability,
                turboshaft_any_of_2aecf::<SharedFunctionInfo_Inlineability, __tuple_impl_960a>::new_Inlineability_ref(
                    &SharedFunctionInfo::kHasOptimizationDisabled,
                    &SharedFunctionInfo::kMayContainBreakPoints,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"inlineability == turboshaft::any_of(SharedFunctionInfo::kHasOptimizationDisabled, SharedFunctionInfo::kMayContainBreakPoints)");
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_i8_array_ref::<StdoutStream, 70>(
                            op_shl_StdoutStream_f868(
                                op_shl_i8_array_ref::<StdoutStream, 7>(
                                    op_shl_StdoutStream_f868(
                                        op_shl_i8_array_ref::<StdoutStream, 14>(
                                            t_1.live(),
                                            c"Not inlining ".as_ptr() as *const [i8; 14],
                                        ),
                                        shared_info.compiler_op_deref_const_3823a(),
                                    ),
                                    c" into ".as_ptr() as *const [i8; 7],
                                ),
                                outer_shared_info,
                            ),
                            c" because it had its optimization disabled or may contain breakpoints.".as_ptr()
                                as *const [i8; 70],
                        ),
                        c"\n".as_ptr() as *const [i8; 2],
                    );
                }
            }
            return Reducer::NoChange();
        }
        // NOTE: Even though we bailout in the kHasOptimizationDisabled case above, we
        // won't notice if the function's optimization is disabled after this point.

        // Constructor must be constructable.
        if Node::opcode(node) == IrOpcode::kJSConstruct
            && !IsConstructable(SharedFunctionInfoRef::kind(
                OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                    &mut shared_info.compiler_op_arrow_const_f554e(),
                ),
            ))
        {
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_i8_array_ref::<StdoutStream, 43>(
                            op_shl_StdoutStream_f868(
                                op_shl_i8_array_ref::<StdoutStream, 7>(
                                    op_shl_StdoutStream_f868(
                                        op_shl_i8_array_ref::<StdoutStream, 14>(
                                            t_2.live(),
                                            c"Not inlining ".as_ptr() as *const [i8; 14],
                                        ),
                                        shared_info.compiler_op_deref_const_3823a(),
                                    ),
                                    c" into ".as_ptr() as *const [i8; 7],
                                ),
                                outer_shared_info,
                            ),
                            c" because constructor is not constructable.".as_ptr() as *const [i8; 43],
                        ),
                        c"\n".as_ptr() as *const [i8; 2],
                    );
                }
            }
            return Reducer::NoChange();
        }
        // Class constructors are callable, but [[Call]] will raise an exception.
        // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
        if Node::opcode(node) == IrOpcode::kJSCall
            && IsClassConstructor(SharedFunctionInfoRef::kind(
                OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                    &mut shared_info.compiler_op_arrow_const_f554e(),
                ),
            ))
        {
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t_3, StdoutStream);
                    StdoutStream::ctor(t_3.p());
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_i8_array_ref::<StdoutStream, 40>(
                            op_shl_StdoutStream_f868(
                                op_shl_i8_array_ref::<StdoutStream, 7>(
                                    op_shl_StdoutStream_f868(
                                        op_shl_i8_array_ref::<StdoutStream, 14>(
                                            t_3.live(),
                                            c"Not inlining ".as_ptr() as *const [i8; 14],
                                        ),
                                        shared_info.compiler_op_deref_const_3823a(),
                                    ),
                                    c" into ".as_ptr() as *const [i8; 7],
                                ),
                                outer_shared_info,
                            ),
                            c" because callee is a class constructor.".as_ptr() as *const [i8; 40],
                        ),
                        c"\n".as_ptr() as *const [i8; 2],
                    );
                }
            }
            return Reducer::NoChange();
        }
        // To ensure inlining always terminates, we have an upper limit on inlining
        // the nested calls.
        let mut nesting_level: i32 = 0;
        let mut frame_state = call.frame_state().base.base.to_Node_ptr();
        while Node::opcode(frame_state) == IrOpcode::kFrameState {
            nesting_level = nesting_level.wrapping_add(1);
            if nesting_level > kMaxDepthForInlining {
                if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                    {
                        rt::temp!(t_4, StdoutStream);
                        StdoutStream::ctor(t_4.p());
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_i8_array_ref::<StdoutStream, 68>(
                                op_shl_StdoutStream_f868(
                                    op_shl_i8_array_ref::<StdoutStream, 7>(
                                        op_shl_StdoutStream_f868(
                                            op_shl_i8_array_ref::<StdoutStream, 14>(
                                                t_4.live(),
                                                c"Not inlining ".as_ptr() as *const [i8; 14],
                                            ),
                                            shared_info.compiler_op_deref_const_3823a(),
                                        ),
                                        c" into ".as_ptr() as *const [i8; 7],
                                    ),
                                    outer_shared_info,
                                ),
                                c" because call has exceeded the maximum depth for function inlining.".as_ptr()
                                    as *const [i8; 68],
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        );
                    }
                }
                return Reducer::NoChange();
            }
            frame_state = FrameState::new(frame_state).outer_frame_state();
        }
        let mut exception_target: *mut Node = std::ptr::null_mut::<Node>();
        NodeProperties::IsExceptionalCall(node, &raw mut exception_target);
        // JSInliningHeuristic has already filtered candidates without a BytecodeArray
        // based on SharedFunctionInfoRef::GetInlineability. For the inlineable ones
        // (kIsInlineable), the broker holds a reference to the bytecode array, which
        // prevents it from getting flushed.  Therefore, the following check should
        // always hold true.
        rt::check!(
            SharedFunctionInfoRef::is_compiled(OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                &mut shared_info.compiler_op_arrow_const_f554e()
            )),
            V8_Fatal,
            c"shared_info->is_compiled()"
        );
        if OptimizedCompilationInfo::source_positions((*this).info_)
            && !SharedFunctionInfo::AreSourcePositionsAvailable_LocalIsolate(
                SharedFunctionInfoRef::object(OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                    &mut shared_info.compiler_op_arrow_const_f554e(),
                ))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                JSHeapBroker::local_isolate_or_isolate(Self::broker(this)),
            )
        {
            // This case is expected to be very rare, since we generate source
            // positions for all functions when debugging or profiling are turned
            // on (see Isolate::NeedsDetailedOptimizedCodeLineInfo). Source
            // positions should only be missing here if there is a race between 1)
            // enabling/disabling the debugger/profiler, and 2) this compile job.
            // In that case, we simply don't inline.
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t_5, StdoutStream);
                    StdoutStream::ctor(t_5.p());
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_i8_array_ref::<StdoutStream, 39>(
                            op_shl_StdoutStream_f868(
                                op_shl_i8_array_ref::<StdoutStream, 7>(
                                    op_shl_StdoutStream_f868(
                                        op_shl_i8_array_ref::<StdoutStream, 14>(
                                            t_5.live(),
                                            c"Not inlining ".as_ptr() as *const [i8; 14],
                                        ),
                                        shared_info.compiler_op_deref_const_3823a(),
                                    ),
                                    c" into ".as_ptr() as *const [i8; 7],
                                ),
                                outer_shared_info,
                            ),
                            c" because source positions are missing.".as_ptr() as *const [i8; 39],
                        ),
                        c"\n".as_ptr() as *const [i8; 2],
                    );
                }
            }
            return Reducer::NoChange();
        }
        // Determine the target's feedback vector and its context.
        let mut context = std::ptr::null_mut::<Node>();
        let feedback_cell = Self::DetermineCallContext(this, node, &raw mut context);
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t_6, StdoutStream);
                StdoutStream::ctor(t_6.p());
                op_shl_i8_array_ref::<StdoutStream, 2>(
                    op_shl_i8_ptr_ref::<StdoutStream>(
                        op_shl_StdoutStream_f868(
                            op_shl_i8_array_ref::<StdoutStream, 7>(
                                op_shl_StdoutStream_f868(
                                    op_shl_i8_array_ref::<StdoutStream, 10>(
                                        t_6.live(),
                                        c"Inlining ".as_ptr() as *const [i8; 10],
                                    ),
                                    shared_info.compiler_op_deref_const_3823a(),
                                ),
                                c" into ".as_ptr() as *const [i8; 7],
                            ),
                            outer_shared_info,
                        ),
                        if !exception_target.is_null() { c" (inside try-block)".as_ptr() } else { rt::EMPTY.as_ptr() },
                    ),
                    c"\n".as_ptr() as *const [i8; 2],
                );
            }
        }
        // ----------------------------------------------------------------
        // After this point, we've made a decision to inline this function.
        // We shall not bailout from inlining if we got here.

        let bytecode_array = SharedFunctionInfoRef::GetBytecodeArray(
            OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                &mut shared_info.compiler_op_arrow_const_f554e(),
            ),
            Self::broker(this),
        );
        // Remember that we inlined this function.
        let inlining_id = OptimizedCompilationInfo::AddInlinedFunction(
            (*this).info_,
            SharedFunctionInfoRef::object(OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                &mut shared_info.compiler_op_arrow_const_f554e(),
            )),
            BytecodeArrayRef::object(&raw const bytecode_array),
            SourcePositionTable::GetSourcePosition_Node_ptr((*this).source_positions_, node),
        );
        if (*v8_flags.p()).profile_guided_optimization.to_bool()
            && FeedbackCellRef::feedback_vector(&raw const feedback_cell, Self::broker(this)).has_value()
            && FeedbackVector::invocation_count_before_stable_RelaxedLoadTag(
                FeedbackVectorRef::object(
                    &FeedbackCellRef::feedback_vector(&raw const feedback_cell, Self::broker(this))
                        .compiler_value_const_6f6c0(),
                )
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                kRelaxedLoad,
            ) as i32
                > (*v8_flags.p()).invocation_count_for_early_optimization.to_i32()
        {
            OptimizedCompilationInfo::set_could_not_inline_all_candidates((*this).info_);
        }
        // Create the subgraph for the inlinee.
        let start_node: *mut Node;
        let end: *mut Node;
        {
            // Run the BytecodeGraphBuilder to create the subgraph.
            let _scope = rt::scoped(TFGraph_SubgraphScope::new(Self::graph(this)));
            let mut flags = <Flags<u8>>::base_new_T_a7beb(bytecode_graph_builder_flag::kSkipFirstStackAndTierupCheck);
            if OptimizedCompilationInfo::analyze_environment_liveness((*this).info_) {
                <Flags<u8>>::base_op_or_assign_T_c7051(
                    &raw mut flags,
                    bytecode_graph_builder_flag::kAnalyzeEnvironmentLiveness,
                );
            }
            if OptimizedCompilationInfo::bailout_on_uninitialized((*this).info_) {
                <Flags<u8>>::base_op_or_assign_T_c7051(
                    &raw mut flags,
                    bytecode_graph_builder_flag::kBailoutOnUninitialized,
                );
            }
            let frequency = *call.frequency();
            BuildGraphFromBytecode(
                Self::broker(this),
                Self::zone(this),
                shared_info.compiler_op_deref_const_3823a(),
                bytecode_array,
                feedback_cell,
                BytecodeOffset::None_(),
                Self::jsgraph(this),
                &raw const frequency,
                (*this).source_positions_,
                (*this).node_origins_,
                inlining_id,
                OptimizedCompilationInfo::code_kind((*this).info_),
                flags,
                OptimizedCompilationInfo::tick_counter((*this).info_),
                &ObserveNodeInfo::new(),
            );
            // Extract the inlinee start/end nodes.
            start_node = TFGraph::start(Self::graph(this));
            end = TFGraph::end(Self::graph(this));
        }
        let start = StartNode::new(start_node);
        // If we are inlining into a surrounding exception handler, we collect all
        // potentially throwing nodes within the inlinee that are not handled locally
        // by the inlinee itself. They are later wired into the surrounding handler.
        let mut uncaught_subcalls = ZoneVector::<*mut Node>::new((*this).local_zone_);
        if !exception_target.is_null() {
            // Find all uncaught 'calls' in the inlinee.
            rt::local!(inlined_nodes, AllNodes);
            AllNodes::ctor_Node_ptr(inlined_nodes, (*this).local_zone_, end, Self::graph(this), true);
            for subnode in rt::values(
                ZoneVector::<*mut Node>::begin(&raw mut (*inlined_nodes).reachable),
                ZoneVector::<*mut Node>::end(&raw mut (*inlined_nodes).reachable),
            ) {
                // Every possibly throwing node should get {IfSuccess} and {IfException}
                // projections, unless there already is local exception handling.
                if Operator::HasProperty(Node::op(subnode), Operator::kNoThrow) {
                    continue;
                }
                if !NodeProperties::IsExceptionalCall(subnode, std::ptr::null_mut::<*mut Node>()) {
                    ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut uncaught_subcalls, &raw const subnode);
                }
            }
        }
        let mut frame_state = call.frame_state();
        let mut new_target = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        // Inline {JSConstruct} requires some additional magic.
        if Node::opcode(node) == IrOpcode::kJSConstruct {
            let n = JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(node);
            new_target = JSConstructNodeBase::<1004>::new_target(&raw const n).to_Node_ptr();
            // Insert nodes around the call that model the behavior required for a
            // constructor dispatch (allocate implicit receiver and check return value).
            // This models the behavior usually accomplished by our {JSConstructStub}.
            // Note that the context has to be the callers context (input to call node).
            // Also note that by splitting off the {JSCreate} piece of the constructor
            // call, we create an observable deoptimization point after the receiver
            // instantiation but before the invocation (i.e. inside {JSConstructStub}
            // where execution continues at {construct_stub_create_deopt_pc_offset}).
            let mut receiver = JSGraph::TdzHoleConstant(Self::jsgraph(this)).to_Node_ptr(); // Implicit receiver.
            let caller_context = NodeProperties::GetContextInput(node);
            if NeedsImplicitReceiver(shared_info.compiler_op_deref_const_3823a()) {
                let mut effect = n.base.base.effect();
                let control = n.base.base.control();
                let m = HeapObjectMatcher::new(new_target);
                let frame_state_inside: *mut Node =
                    if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
                        && ObjectRef::IsJSFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
                    {
                        // If {new_target} is a JSFunction, then we cannot deopt in the
                        // NewObject call. Therefore we do not need the artificial frame state.
                        frame_state.base.base.to_Node_ptr()
                    } else {
                        Self::CreateArtificialFrameState(
                            this,
                            node,
                            frame_state,
                            JSConstructNodeBase::<1004>::compiler_ArgumentCount_const_394ce(&raw const n),
                            frame_state_type::kConstructCreateStub,
                            shared_info.compiler_op_deref_const_3823a(),
                            OptionalRef::<BytecodeArrayRef>::new_BytecodeArrayRef(bytecode_array),
                            caller_context,
                            std::ptr::null_mut::<Node>(),
                        )
                        .base
                        .base
                        .to_Node_ptr()
                    };
                let create = TFGraph::NewNode_Node_ptr_0334(
                    Self::graph(this),
                    JSOperatorBuilder::Create(Self::javascript(this)),
                    call.target(),
                    new_target,
                    caller_context,
                    frame_state_inside,
                    effect,
                    control,
                );
                ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut uncaught_subcalls, &raw const create); // Adds {IfSuccess} & {IfException}.
                NodeProperties::ReplaceControlInput(node, create, 0);
                NodeProperties::ReplaceEffectInput(node, create, 0);
                // Placeholder to hold {node}'s value dependencies while {node} is
                // replaced.
                let dummy = TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Dead(Self::common(this)));
                NodeProperties::ReplaceUses(node, dummy, node, node, node);
                // Insert a check of the return value to determine whether the return
                // value or the implicit receiver should be selected as a result of the
                // call.
                let check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ObjectIsReceiver(Self::simplified(this)),
                    node,
                );
                let result = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Select(
                        Self::common(this),
                        machine_representation::kTagged,
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    check,
                    node,
                    create,
                );
                receiver = create; // The implicit receiver.
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    dummy,
                    result,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
            } else if IsDerivedConstructor(SharedFunctionInfoRef::kind(OptionalRef_ArrowOperatorHelper::<
                SharedFunctionInfoRef,
            >::op_arrow(
                &mut shared_info.compiler_op_arrow_const_f554e(),
            ))) {
                let node_success = NodeProperties::FindSuccessfulControlProjection(node);
                let is_receiver = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ObjectIsReceiver(Self::simplified(this)),
                    node,
                );
                let branch_is_receiver = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Branch(
                        Self::common(this),
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    is_receiver,
                    node_success,
                );
                let branch_is_receiver_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfTrue(Self::common(this)),
                    branch_is_receiver,
                );
                let mut branch_is_receiver_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfFalse(Self::common(this)),
                    branch_is_receiver,
                );
                branch_is_receiver_false = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    JSOperatorBuilder::CallRuntime(Self::javascript(this), Runtime::kThrowConstructorReturnedNonObject),
                    caller_context,
                    NodeProperties::GetFrameStateInput(node),
                    node,
                    branch_is_receiver_false,
                );
                ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                    &raw mut uncaught_subcalls,
                    &raw const branch_is_receiver_false,
                );
                branch_is_receiver_false = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Throw(Self::common(this)),
                    branch_is_receiver_false,
                    branch_is_receiver_false,
                );
                AdvancedReducer::MergeControlToEnd(
                    this as *mut AdvancedReducer,
                    Self::graph(this),
                    Self::common(this),
                    branch_is_receiver_false,
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node_success,
                    node_success,
                    node_success,
                    branch_is_receiver_true,
                );
                // Fix input destroyed by the above {ReplaceWithValue} call.
                NodeProperties::ReplaceControlInput(branch_is_receiver, node_success, 0);
            }
            Node::ReplaceInput(node, JSCallNodeBase::<997>::ReceiverIndex(), receiver);
            // Insert a construct stub frame into the chain of frame states. This will
            // reconstruct the proper frame when deoptimizing within the constructor.
            frame_state = Self::CreateArtificialFrameState(
                this,
                node,
                frame_state,
                0,
                frame_state_type::kConstructInvokeStub,
                shared_info.compiler_op_deref_const_3823a(),
                OptionalRef::<BytecodeArrayRef>::new_BytecodeArrayRef(bytecode_array),
                caller_context,
                std::ptr::null_mut::<Node>(),
            );
        }
        // Insert a JSConvertReceiver node for sloppy callees. Note that the context
        // passed into this node has to be the callees context (loaded above).
        if Node::opcode(node) == IrOpcode::kJSCall
            && is_sloppy(SharedFunctionInfoRef::language_mode(
                OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                    &mut shared_info.compiler_op_arrow_const_f554e(),
                ),
            ))
            && !SharedFunctionInfoRef::native(OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                &mut shared_info.compiler_op_arrow_const_f554e(),
            ))
        {
            let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
            if NodeProperties::CanBePrimitive(Self::broker(this), call.receiver(), effect) {
                let p = CallParametersOf(Node::op(node));
                let global_proxy = JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    NativeContextRef::global_proxy_object(
                        &JSHeapBroker::target_native_context(Self::broker(this)),
                        Self::broker(this),
                    )
                    .base
                    .base
                    .base
                    .base,
                    Self::broker(this),
                );
                let mut receiver = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_435b(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ConvertReceiver(
                            Self::simplified(this),
                            CallParameters::convert_mode(p),
                        ),
                        call.receiver(),
                        JSGraph::ConstantNoHole_ObjectRef(
                            Self::jsgraph(this),
                            JSHeapBroker::target_native_context(Self::broker(this)).base.base.base,
                            Self::broker(this),
                        ),
                        global_proxy,
                        effect,
                        start,
                    ),
                );
                NodeProperties::ReplaceValueInput(node, receiver, JSCallNodeBase::<997>::ReceiverIndex());
                NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
            }
        }
        // Insert inlined extra arguments if required. The callees formal parameter
        // count have to match the number of arguments passed to the call.
        let parameter_count = BytecodeArrayRef::parameter_count_without_receiver(&raw const bytecode_array) as i32;
        if call.argument_count() != parameter_count {
            frame_state = Self::CreateArtificialFrameState(
                this,
                node,
                frame_state,
                call.argument_count(),
                frame_state_type::kInlinedExtraArguments,
                shared_info.compiler_op_deref_const_3823a(),
                OptionalRef::<BytecodeArrayRef>::new_BytecodeArrayRef(bytecode_array),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
        }
        Self::InlineCall(
            this,
            node,
            new_target,
            context,
            frame_state.base.base.to_Node_ptr(),
            start,
            end,
            exception_target,
            &raw const uncaught_subcalls,
            call.argument_count(),
        )
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { JSGraph::javascript(Self::jsgraph(this)) }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}

/// The JSInliner provides the core graph inlining machinery. Note that this
/// class only deals with the mechanics of how to inline one graph into another,
/// heuristics that decide what and how much to inline are beyond its scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliner {
    pub base: AdvancedReducer,
    pub local_zone_: *mut Zone,
    pub info_: *mut OptimizedCompilationInfo,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    pub source_positions_: *mut SourcePositionTable,
    pub node_origins_: *mut NodeOriginTable,
    pub wasm_native_module_: *const NativeModule,
    /// Inline not only the wasm wrapper but also the wasm function itself if
    /// inlining into JavaScript is supported and the function is small enough.
    pub inline_wasm_fct_if_supported_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliner_vtable {
    pub destroy: unsafe fn(*mut JSInliner),
    pub delete: unsafe fn(*mut JSInliner),
    pub reducer_name: unsafe fn(*const JSInliner) -> *const i8,
    pub Finalize: unsafe fn(*mut JSInliner),
    pub Reduce: unsafe fn(*mut JSInliner, *mut Node) -> Reduction,
}

pub static JSInliner_VTABLE: rt::Const<(rt::VTable<JSInliner_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSInliner_vtable {
        destroy: JSInliner::dtor,
        delete: |p0| unsafe {
            JSInliner::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: JSInliner::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: JSInliner::Reduce,
    },
},));

impl JSInliner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        local_zone: *mut Zone,
        info: *mut OptimizedCompilationInfo,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
        wasm_native_module: *const NativeModule,
        inline_wasm_fct_if_supported: bool,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const JSInliner_VTABLE.0.0.slots as *const rt::Table;
        (*this).local_zone_ = local_zone;
        (*this).info_ = info;
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
        (*this).source_positions_ = source_positions;
        (*this).node_origins_ = node_origins;
        (*this).wasm_native_module_ = wasm_native_module;
        (*this).inline_wasm_fct_if_supported_ = inline_wasm_fct_if_supported;
        // In case WebAssembly is disabled.
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSInliner".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn WasmFunctionNameForTrace(
        ret: *mut basic_string<i8>,
        native_module: *mut NativeModule,
        fct_index: i32,
    ) {
        rt::local!(builder, StringBuilder);
        StringBuilder::ctor(builder);
        let _builder = rt::guard(builder);
        NamesProvider::PrintFunctionName(
            NativeModule::GetNamesProvider(native_module),
            builder,
            fct_index as u32,
            NamesProvider::kWasmInternal,
            NamesProvider::kDontPrintIndex,
        );
        if StringBuilder::length(builder) == 0 {
            <basic_string<i8>>::ctor_0(ret, c"<no name>".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        <basic_string<i8>>::ctor_i8_ptr(
            ret,
            StringBuilder::start(builder),
            StringBuilder::length(builder),
            rt::zeroed!(allocator<i8>),
        );
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).local_zone_ }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    /// TODO(neis): Make heap broker a component of JSGraph?
    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate((*this).jsgraph_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliner_WasmInlineResult {
    pub can_inline_body: bool,
    pub body_start: *mut Node,
    pub body_end: *mut Node,
}

impl JSInliner_WasmInlineResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            can_inline_body: false,
            body_start: std::ptr::null_mut::<Node>(),
            body_end: std::ptr::null_mut::<Node>(),
        }
    }
}
