// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-inlining.cc, src/compiler/js-inlining.h

use crate::lib::memory::allocator;
use crate::lib::optional::NULLOPT;
use crate::lib::ostream::{shl, shl_2, shl_3, shl_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::vector::{VectorInlinedFunctionHolder, VectorWasmFunction};
use crate::src::base::flags::FlagsBytecodeGraphBuilderFlag;
use crate::src::base::logging::{check, check_eq, cmp_le_impl_i32, unreachable, v8_fatal};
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
    ArrowOperatorHelper, BytecodeArrayRef, FeedbackCellRef, FeedbackVectorRef, JSFunctionRef, NativeContextRef,
    ObjectRef, OptionalRef, SharedFunctionInfoRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_operator::{
    CallFrequency, CallParameters, ConstructParameters, JSCallNodeBaseVtable, JSCallOrConstructNode,
    JSConstructNodeBaseVtable, JSCreateClosureNode, JSOperatorBuilder, JSWasmCallNode, JSWasmCallParameters,
    call_parameters_of,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Edge, Effect, InputsConstIterator, Node, UseEdgesIterator};
use crate::src::compiler::node_matchers::{HeapObjectMatcherImpl, ValueMatcherHeapObject};
use crate::src::compiler::node_observer::ObserveNodeInfo;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::simplified_operator::{FieldAccess, SimplifiedOperatorBuilder, feedback_cell_of};
use crate::src::compiler::turbofan_graph::{SubgraphScope, TFGraph};
use crate::src::compiler::turboshaft::utils::any_of;
use crate::src::compiler::wasm_compiler::{build_inlined_js_to_wasm_wrapper, try_wasm_inlining};
use crate::src::copies::base::logging::cmp_eq_impl_shared_function_info_inlineability;
use crate::src::copies::lib::ostream::{shl_shared_function_info_ref, shl_string_2};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::function_kind::{is_class_constructor, is_constructable, is_derived_constructor};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoInlineability};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::Union;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::names_provider::{FunctionNamesBehavior, IndexAsComment, NamesProvider};
use crate::src::wasm::string_builder::StringBuilder;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::{WasmImportData, WasmInternalFunction, WasmTrustedInstanceData};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

/// The JSInliner provides the core graph inlining machinery. Note that this
/// class only deals with the mechanics of how to inline one graph into another,
/// heuristics that decide what and how much to inline are beyond its scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliner {
    pub base: AdvancedReducer,
    pub local_zone: *mut Zone,
    pub info: *mut OptimizedCompilationInfo,
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    pub source_positions: *mut SourcePositionTable,
    pub node_origins: *mut NodeOriginTable,
    pub wasm_native_module: *const NativeModule,
    /// Inline not only the wasm wrapper but also the wasm function itself if
    /// inlining into JavaScript is supported and the function is small enough.
    pub inline_wasm_fct_if_supported: bool,
}

impl JSInliner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInlineResult {
    pub can_inline_body: bool,
    pub body_start: *mut Node,
    pub body_end: *mut Node,
}

impl JSInliner {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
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
        (*this).base.base.vptr = &raw const JS_INLINER_VTABLE.0.0.slots as *const rt::Table;
        (*this).local_zone = local_zone;
        (*this).info = info;
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
        (*this).source_positions = source_positions;
        (*this).node_origins = node_origins;
        (*this).wasm_native_module = wasm_native_module;
        (*this).inline_wasm_fct_if_supported = inline_wasm_fct_if_supported;
        // In case WebAssembly is disabled.
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSInliner".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction { unreachable!() }

    #[inline]
    pub unsafe fn wasm_function_name_for_trace(
        ret: *mut basic_string<i8>,
        native_module: *mut NativeModule,
        fct_index: i32,
    ) {
        rt::object!(builder = StringBuilder::construct());
        NamesProvider::print_function_name(
            NativeModule::get_names_provider(native_module),
            builder,
            fct_index as u32,
            FunctionNamesBehavior::WasmInternal,
            IndexAsComment::DontPrintIndex,
        );
        if StringBuilder::length(builder) == 0 {
            <basic_string<i8>>::construct_with_s(ret, c"<no name>".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        <basic_string<i8>>::construct_with_s_and_n(
            ret,
            StringBuilder::start(builder),
            StringBuilder::length(builder),
            rt::zeroed!(allocator<i8>),
        );
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).local_zone }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    /// TODO(neis): Make heap broker a component of JSGraph?
    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate((*this).jsgraph) }
}

impl WasmInlineResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            can_inline_body: false,
            body_start: std::ptr::null_mut::<Node>(),
            body_end: std::ptr::null_mut::<Node>(),
        }
    }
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
    type_info: std::ptr::null(),
    slots: JSInlinerVtable {
        destroy: JSInliner::destroy,
        delete: |p0| unsafe {
            JSInliner::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: JSInliner::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: JSInliner::reduce,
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
    pub call: *mut Node,
}

impl JSCallAccessor {
    #[inline]
    pub unsafe fn new(call: *mut Node) -> Self { Self { call } }

    #[inline]
    pub unsafe fn target(self) -> *mut Node { Node::input_at(self.call, JSCallOrConstructNode::target_index()) }

    #[inline]
    pub unsafe fn receiver(self) -> *mut Node {
        JSCallNodeBaseVtable::<997>::receiver(&JSCallNodeBaseVtable::<997>::new(self.call)).to_node_ptr()
    }

    #[inline]
    pub unsafe fn frame_state(self) -> FrameState { FrameState::new(NodeProperties::get_frame_state_input(self.call)) }

    #[inline]
    pub unsafe fn argument_count(self) -> i32 {
        if matches!(Node::opcode(self.call), IrOpcodeValue::JSCall) {
            JSCallNodeBaseVtable::<997>::argument_count(&JSCallNodeBaseVtable::<997>::new(self.call))
        } else {
            JSConstructNodeBaseVtable::<1004>::argument_count(&JSConstructNodeBaseVtable::<1004>::new(self.call))
        }
    }

    #[inline]
    pub unsafe fn frequency(self) -> *const CallFrequency {
        if matches!(Node::opcode(self.call), IrOpcodeValue::JSCall) {
            CallParameters::frequency(JSCallNodeBaseVtable::<997>::parameters(&JSCallNodeBaseVtable::<997>::new(
                self.call,
            )))
        } else {
            ConstructParameters::frequency(JSConstructNodeBaseVtable::<1004>::parameters(&JSConstructNodeBaseVtable::<
                1004,
            >::new(self.call)))
        }
    }
}

impl JSInliner {
    pub unsafe fn inline_js_wasm_call(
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
        Self::inline_call(
            this,
            call,
            new_target,
            context,
            frame_state,
            start,
            end,
            exception_target,
            uncaught_subcalls,
            JSWasmCallParameters::arity_without_implicit_args(JSWasmCallNode::parameters(&raw const n)),
        )
    }

    pub unsafe fn inline_call(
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
        let range = Node::use_edges(start.base.base.arrow());
        let mut begin = range.begin();
        let end_2 = range.end();
        while begin.ne(end_2) {
            let mut edge = begin.deref();
            let use_ = edge.from();
            match Node::opcode(use_) {
                IrOpcodeValue::Parameter => {
                    let index: i32 = 1i32.wrapping_add(parameter_index_of(Node::op(use_)));
                    if index < inliner_inputs && index < inlinee_new_target_index {
                        // There is an input from the call, and the index is a value
                        // projection but not the context, so rewire the input.
                        AdvancedReducer::replace_with_replacement(
                            this as *mut AdvancedReducer,
                            use_,
                            Node::input_at(call, index),
                        );
                    } else if index == inlinee_new_target_index {
                        // The projection is requesting the new target value.
                        AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, use_, new_target);
                    } else if index == inlinee_arity_index {
                        // The projection is requesting the number of arguments.
                        AdvancedReducer::replace_with_replacement(
                            this as *mut AdvancedReducer,
                            use_,
                            JSGraph::constant_no_hole(Self::jsgraph(this), argument_count as f64),
                        );
                    } else if index == inlinee_context_index {
                        // The projection is requesting the inlinee function context.
                        AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, use_, context);
                    } else {
                        // Using the dispatch handle here isn't currently supported.
                        // Call has fewer arguments than required, fill with undefined.
                        AdvancedReducer::replace_with_replacement(
                            this as *mut AdvancedReducer,
                            use_,
                            JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
                        );
                    }
                }
                _ => {
                    if NodeProperties::is_effect_edge(edge) {
                        Edge::update_to(&raw mut edge, effect);
                    } else if NodeProperties::is_control_edge(edge) {
                        Edge::update_to(&raw mut edge, control);
                    } else if NodeProperties::is_frame_state_edge(edge) {
                        Edge::update_to(&raw mut edge, frame_state);
                    } else {
                        unreachable!();
                    }
                }
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        if !exception_target.is_null() {
            // Link uncaught calls in the inlinee to {exception_target}
            let subcall_count = ZoneVector::<*mut Node>::size(uncaught_subcalls) as i32;
            if subcall_count > 0 {
                if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        shl::<StdoutStream, 2>(
                            shl::<StdoutStream, 42>(
                                shl::<StdoutStream, 41>(
                                    shl_3::<StdoutStream, i32>(
                                        shl::<StdoutStream, 18>(t.live(), rt::literal(b"Inlinee contains \0")),
                                        subcall_count,
                                    ),
                                    rt::literal(b" calls without local exception handler; \0"),
                                ),
                                rt::literal(b"linking to surrounding exception handler.\0"),
                            ),
                            rt::literal(b"\n\0"),
                        );
                    }
                }
            }
            let mut on_exception_nodes = ZoneVector::<*mut Node>::new((*this).local_zone);
            for subcall in rt::values(
                ZoneVector::<*mut Node>::begin_const(uncaught_subcalls),
                ZoneVector::<*mut Node>::end_const(uncaught_subcalls),
            ) {
                let on_success = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_success(Self::common(this)),
                    subcall,
                );
                NodeProperties::replace_uses(subcall, subcall, subcall, on_success, std::ptr::null_mut::<Node>());
                NodeProperties::replace_control_input(on_success, subcall, 0);
                let on_exception = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_exception(Self::common(this)),
                    subcall,
                    subcall,
                );
                ZoneVector::<*mut Node>::push_back(&raw mut on_exception_nodes, &raw const on_exception);
            }
            if subcall_count > 0 {
                let control_output = TFGraph::new_node_with_input_count(
                    Self::graph(this),
                    CommonOperatorBuilder::merge(Self::common(this), subcall_count),
                    subcall_count,
                    ZoneVector::<*mut Node>::front(&raw mut on_exception_nodes),
                    false,
                );
                let mut values_effects = ZoneVector::<*mut Node>::new((*this).local_zone);
                ZoneVector::<*mut Node>::assign_zone_vector(&raw mut values_effects, &raw const on_exception_nodes);
                ZoneVector::<*mut Node>::push_back(&raw mut values_effects, &raw const control_output);
                let value_output = TFGraph::new_node_with_input_count(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, subcall_count),
                    subcall_count.wrapping_add(1),
                    ZoneVector::<*mut Node>::front(&raw mut values_effects),
                    false,
                );
                let effect_output = TFGraph::new_node_with_input_count(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), subcall_count),
                    subcall_count.wrapping_add(1),
                    ZoneVector::<*mut Node>::front(&raw mut values_effects),
                    false,
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    exception_target,
                    value_output,
                    effect_output,
                    control_output,
                );
            } else {
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    exception_target,
                    exception_target,
                    exception_target,
                    MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph),
                );
            }
        }
        let mut values = ZoneVector::<*mut Node>::new((*this).local_zone);
        let mut effects = ZoneVector::<*mut Node>::new((*this).local_zone);
        let mut controls = ZoneVector::<*mut Node>::new((*this).local_zone);
        let range_2 = Node::inputs(end);
        let mut begin_2 = range_2.begin();
        let end_3 = range_2.end();
        while begin_2.ne(end_3) {
            let input = begin_2.deref();
            match Node::opcode(input) {
                IrOpcodeValue::Return => {
                    ZoneVector::<*mut Node>::push_back_move(
                        &raw mut values,
                        &mut NodeProperties::get_value_input(input, 1),
                    );
                    ZoneVector::<*mut Node>::push_back_move(
                        &raw mut effects,
                        &mut NodeProperties::get_effect_input(input, 0),
                    );
                    ZoneVector::<*mut Node>::push_back_move(
                        &raw mut controls,
                        &mut NodeProperties::get_control_input(input, 0),
                    );
                }
                IrOpcodeValue::Deoptimize | IrOpcodeValue::Terminate | IrOpcodeValue::Throw => {
                    AdvancedReducer::merge_control_to_end(
                        this as *mut AdvancedReducer,
                        Self::graph(this),
                        Self::common(this),
                        input,
                    );
                }
                _ => {
                    unreachable!();
                }
            }
            InputsConstIterator::inc(&raw mut begin_2);
        }
        // Depending on whether the inlinee produces a value, we either replace value
        // uses with said value or kill value uses if no value can be returned.
        if !ZoneVector::<*mut Node>::empty(&raw const values) {
            let input_count = ZoneVector::<*mut Node>::size(&raw const controls) as i32;
            let control_output = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), input_count),
                input_count,
                ZoneVector::<*mut Node>::front(&raw mut controls),
                false,
            );
            ZoneVector::<*mut Node>::push_back(&raw mut values, &raw const control_output);
            ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const control_output);
            let value_output = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, input_count),
                ZoneVector::<*mut Node>::size(&raw const values) as i32,
                ZoneVector::<*mut Node>::front(&raw mut values),
                false,
            );
            let effect_output = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), input_count),
                ZoneVector::<*mut Node>::size(&raw const effects) as i32,
                ZoneVector::<*mut Node>::front(&raw mut effects),
                false,
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                call,
                value_output,
                effect_output,
                control_output,
            );
            Reducer::changed(value_output)
        } else {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                call,
                MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph),
                MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph),
                MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph),
            );
            Reducer::changed(call)
        }
    }

    /// TODO(victorgomes): This function is used to create 3 *quite* different
    /// artificial frame states, we should perhaps split it into three different
    /// functions.
    pub unsafe fn create_artificial_frame_state(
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
            argument_count.wrapping_add(JSCallOrConstructNode::RECEIVER_OR_NEW_TARGET_INPUT_COUNT);
        let _cmp = cmp_le_impl_i32(argument_count_with_receiver, MAX_UINT16);
        rt::check!(_cmp, v8_fatal, c"argument_count_with_receiver <= kMaxUInt16");
        let mut bytecode_array_handle = Handle::<BytecodeArray>::new();
        if maybe_bytecode_array.has_value() {
            bytecode_array_handle = BytecodeArrayRef::object(ArrowOperatorHelper::<BytecodeArrayRef>::arrow(
                &mut maybe_bytecode_array.arrow(),
            ));
        }
        let state_info = CommonOperatorBuilder::create_frame_state_function_info(
            Self::common(this),
            frame_state_type,
            argument_count_with_receiver as u16,
            0,
            0,
            SharedFunctionInfoRef::object(&raw const shared),
            bytecode_array_handle,
        );
        let op = CommonOperatorBuilder::frame_state(
            Self::common(this),
            BytecodeOffset::none(),
            OutputFrameStateCombine::ignore(),
            state_info,
        );
        let op0 = CommonOperatorBuilder::state_values(Self::common(this), 0, SparseInputMask::dense());
        let node0 = TFGraph::new_node_2(Self::graph(this), op0);
        let skip_params = matches!(frame_state_type, FrameStateType::WasmInlinedIntoJS);
        let params_node: *mut Node = if skip_params {
            // For wasm inlined into JS the frame state doesn't need to be used for
            // deopts. Also, due to different calling conventions, there isn't a
            // receiver at input 1. We still need to store an undefined node here as the
            // code requires this state values to have at least 1 entry.
            // TODO(mliedtke): Can we clean up the FrameState handling, so that wasm
            // inline FrameStates are closer to JS FrameStates without affecting
            // performance?
            let op_param = CommonOperatorBuilder::state_values(Self::common(this), 1, SparseInputMask::dense());
            TFGraph::new_node_operator_t_node::<Undefined>(
                Self::graph(this),
                op_param,
                JSGraph::undefined_constant(Self::jsgraph(this)),
            )
        } else {
            let mut params = ZoneVector::<*mut Node>::new((*this).local_zone);
            ZoneVector::<*mut Node>::push_back_move(
                &raw mut params,
                &mut Node::input_at(node, JSCallOrConstructNode::receiver_or_new_target_index()),
            );
            for i in 0..argument_count {
                ZoneVector::<*mut Node>::push_back_move(
                    &raw mut params,
                    &mut Node::input_at(node, JSCallOrConstructNode::argument_index(i)),
                );
            }
            let op_param = CommonOperatorBuilder::state_values(
                Self::common(this),
                ZoneVector::<*mut Node>::size(&raw const params) as i32,
                SparseInputMask::dense(),
            );
            TFGraph::new_node_with_input_count(
                Self::graph(this),
                op_param,
                ZoneVector::<*mut Node>::size(&raw const params) as i32,
                ZoneVector::<*mut Node>::front(&raw mut params),
                false,
            )
        };
        if context.is_null() {
            context = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        }
        if callee.is_null() {
            callee = Node::input_at(node, JSCallOrConstructNode::target_index());
        }
        FrameState::new(TFGraph::new_node_node_node_node_6(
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

pub unsafe fn needs_implicit_receiver(shared_info: SharedFunctionInfoRef) -> bool {
    !SharedFunctionInfoRef::construct_as_builtin(&raw const shared_info)
        && !is_derived_constructor(SharedFunctionInfoRef::kind(&raw const shared_info))
}

impl JSInliner {
    /// Determines whether the call target of the given call {node} is statically
    /// known and can be used as an inlining candidate. The {SharedFunctionInfo} of
    /// the call target is provided (the exact closure might be unknown).
    pub unsafe fn determine_call_target(this: *mut Self, node: *mut Node) -> OptionalRef<SharedFunctionInfoRef> {
        let target = Node::input_at(node, JSCallOrConstructNode::target_index());
        let match_ = HeapObjectMatcherImpl::new(target);
        // This reducer can handle both normal function calls as well a constructor
        // calls whenever the target is a constant function object, as follows:
        //  - js_call(target:constant, receiver, args..., vector)
        //  - JSConstruct(target:constant, new.target, args..., vector)
        if ValueMatcherHeapObject::has_resolved_value(&raw const match_.base)
            && ObjectRef::is_js_function(&HeapObjectMatcherImpl::ref_(&raw const match_, Self::broker(this)).base)
        {
            let function =
                ObjectRef::as_js_function(&HeapObjectMatcherImpl::ref_(&raw const match_, Self::broker(this)).base);
            // The function might have not been called yet.
            if !JSFunctionRef::feedback_vector(&raw const function, Self::broker(this)).has_value() {
                return OptionalRef::from_nullopt_t(NULLOPT);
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
                return OptionalRef::from_nullopt_t(NULLOPT);
            }
            return OptionalRef::<SharedFunctionInfoRef>::from_ref_shared_function_info_ref(JSFunctionRef::shared(
                &raw const function,
                Self::broker(this),
            ));
        }
        // This reducer can also handle calls where the target is statically known to
        // be the result of a closure instantiation operation, as follows:
        //  - js_call(JSCreateClosure[shared](context), receiver, args..., vector)
        //  - JSConstruct(JSCreateClosure[shared](context),
        //                new.target, args..., vector)
        if match_.base.base.is_js_create_closure() {
            let n = JSCreateClosureNode::new(target);
            let cell = JSCreateClosureNode::get_feedback_cell_ref_checked(&raw const n, Self::broker(this));
            return FeedbackCellRef::shared_function_info(&raw const cell, Self::broker(this));
        } else if match_.base.base.is_check_closure() {
            let cell = make_ref_handle::<FeedbackCell, FeedbackCellRef>(
                Self::broker(this),
                feedback_cell_of(match_.base.base.op()),
            );
            return FeedbackCellRef::shared_function_info(&raw const cell, Self::broker(this));
        }
        OptionalRef::from_nullopt_t(NULLOPT)
    }

    /// Determines statically known information about the call target (assuming that
    /// the call target is known according to {determine_call_target} above). The
    /// following static information is provided:
    ///  - context         : The context (as SSA value) bound by the call target.
    ///  - feedback_vector : The target is guaranteed to use this feedback vector.
    pub unsafe fn determine_call_context(
        this: *mut Self,
        node: *mut Node,
        context_out: *mut *mut Node,
    ) -> FeedbackCellRef {
        let target = Node::input_at(node, JSCallOrConstructNode::target_index());
        let match_ = HeapObjectMatcherImpl::new(target);
        if ValueMatcherHeapObject::has_resolved_value(&raw const match_.base)
            && ObjectRef::is_js_function(&HeapObjectMatcherImpl::ref_(&raw const match_, Self::broker(this)).base)
        {
            let function =
                ObjectRef::as_js_function(&HeapObjectMatcherImpl::ref_(&raw const match_, Self::broker(this)).base);
            // This was already ensured by determine_call_target
            check!(
                JSFunctionRef::feedback_vector(&raw const function, Self::broker(this)).has_value(),
                c"function.feedback_vector(broker()).has_value()"
            );
            // The inlinee specializes to the context from the JSFunction object.
            *context_out = JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSFunctionRef::context(&raw const function, Self::broker(this)).base.base,
                Self::broker(this),
            );
            return JSFunctionRef::raw_feedback_cell(&raw const function, Self::broker(this));
        }
        if match_.base.base.is_js_create_closure() {
            // Load the feedback vector of the target by looking up its vector cell at
            // the instantiation site (we only decide to inline if it's populated).
            let n = JSCreateClosureNode::new(target);
            let cell = JSCreateClosureNode::get_feedback_cell_ref_checked(&raw const n, Self::broker(this));
            // The inlinee uses the locally provided context at instantiation.
            *context_out = NodeProperties::get_context_input(match_.base.base.node());
            return cell;
        } else if match_.base.base.is_check_closure() {
            let cell = make_ref_handle::<FeedbackCell, FeedbackCellRef>(
                Self::broker(this),
                feedback_cell_of(match_.base.base.op()),
            );
            let mut effect = NodeProperties::get_effect_input(node, 0);
            let control = NodeProperties::get_control_input(node, 0);
            {
                let mut t = rt::room!(FieldAccess);
                effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(Self::simplified(this), {
                        t = AccessBuilder::for_js_function_context();
                        &raw const t
                    }),
                    match_.base.base.node(),
                    effect,
                    control,
                );
                *context_out = effect;
            }
            NodeProperties::replace_effect_input(node, effect, 0);
            return cell;
        }
        // Must succeed.
        unreachable!()
    }

    pub unsafe fn try_wasm_inlining(this: *mut Self, call_node: *const JSWasmCallNode) -> WasmInlineResult {
        let wasm_call_params = JSWasmCallNode::parameters(call_node);
        let native_module = JSWasmCallParameters::native_module(wasm_call_params);
        let fct_index = JSWasmCallParameters::function_index(wasm_call_params);
        if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 2>(
                    shl::<StdoutStream, 14>(
                        shl_ptr::<NativeModule>(
                            shl::<StdoutStream, 12>(
                                shl_string_2(
                                    shl::<StdoutStream, 3>(
                                        shl_3::<StdoutStream, i32>(
                                            shl::<StdoutStream, 28>(
                                                t.live(),
                                                rt::literal(b"Considering Wasm function [\0"),
                                            ),
                                            fct_index,
                                        ),
                                        rt::literal(b"] \0"),
                                    ),
                                    {
                                        Self::wasm_function_name_for_trace(t_2.p(), native_module, fct_index);
                                        t_2.live()
                                    },
                                ),
                                rt::literal(b" of module \0"),
                            ),
                            JSWasmCallParameters::native_module(wasm_call_params),
                        ),
                        rt::literal(b" for inlining\0"),
                    ),
                    rt::literal(b"\n\0"),
                );
            }
        }
        if native_module as *const NativeModule != (*this).wasm_native_module {
            // Inlining of multiple wasm modules into the same JS function is not
            // supported.
            if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    shl::<StdoutStream, 2>(
                        shl::<StdoutStream, 65>(
                            t.live(),
                            rt::literal(b"- not inlining: another wasm module is already used for inlining\0"),
                        ),
                        rt::literal(b"\n\0"),
                    );
                }
            }
            return WasmInlineResult {
                can_inline_body: false,
                body_start: std::ptr::null_mut::<Node>(),
                body_end: std::ptr::null_mut::<Node>(),
            };
        }
        if NodeProperties::is_exceptional_call(
            (*call_node).base.base.base.to_node_ptr(),
            std::ptr::null_mut::<*mut Node>(),
        ) {
            // TODO(14034): It would be useful to also support inlining of wasm
            // functions if they are surrounded by a try block which requires further
            // work, so that the wasm trap gets forwarded to the corresponding catch
            // block.
            if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    shl::<StdoutStream, 2>(
                        shl::<StdoutStream, 62>(
                            t.live(),
                            rt::literal(b"- not inlining: wasm inlining into try catch is not supported\0"),
                        ),
                        rt::literal(b"\n\0"),
                    );
                }
            }
            return WasmInlineResult {
                can_inline_body: false,
                body_start: std::ptr::null_mut::<Node>(),
                body_end: std::ptr::null_mut::<Node>(),
            };
        }
        let _graph_scope = rt::scoped(SubgraphScope::new(Self::graph(this)));
        let call_pos = SourcePositionTable::get_source_position(
            (*this).source_positions,
            (*call_node).base.base.base.to_node_ptr(),
        );
        // Calculate hypothetical inlining id, so if we can't inline, we do not add
        // the wasm function to the list of inlined functions.
        let inlining_id =
            VectorInlinedFunctionHolder::size(OptimizedCompilationInfo::inlined_functions((*this).info)) as i32;
        let can_inline_body = try_wasm_inlining(
            fct_index,
            native_module,
            inlining_id,
            Self::jsgraph(this) as *mut MachineGraph,
            (*this).source_positions,
        );
        if can_inline_body {
            let actual_id = OptimizedCompilationInfo::add_inlined_function(
                (*this).info,
                SharedFunctionInfoRef::object(&JSWasmCallParameters::shared_fct_info(wasm_call_params)),
                Handle::<BytecodeArray>::new(),
                call_pos,
            );
            check_eq!(inlining_id, actual_id, c"inlining_id == actual_id");
        }
        WasmInlineResult {
            can_inline_body,
            body_start: TFGraph::start(Self::graph(this)),
            body_end: TFGraph::end(Self::graph(this)),
        }
    }

    pub unsafe fn reduce_js_wasm_call(this: *mut Self, node: *mut Node) -> Reduction {
        let call_node = JSWasmCallNode::new(node);
        let wasm_call_params = JSWasmCallNode::parameters(&raw const call_node);
        let fct_index = JSWasmCallParameters::function_index(wasm_call_params);
        let native_module = JSWasmCallParameters::native_module(wasm_call_params) as *const NativeModule;
        let module = NativeModule::module(native_module);
        let sig = TypeCanonicalizer::lookup_function_signature(
            get_type_canonicalizer(),
            WasmModule::canonical_sig_id(
                module,
                (*VectorWasmFunction::index_const(&raw const (*module).functions, fct_index as usize)).sig_index,
            ),
        );
        // Try "full" inlining of very simple wasm functions (mainly getters / setters
        // for wasm gc objects).
        let mut inline_result = WasmInlineResult::new();
        if (*this).inline_wasm_fct_if_supported && fct_index != -1 && !native_module.is_null() {
            inline_result = Self::try_wasm_inlining(this, &raw const call_node);
        }
        // Create the subgraph for the wrapper inlinee.
        let wrapper_start_node: *mut Node;
        let wrapper_end_node: *mut Node;
        let subgraph_min_node_id: usize;
        {
            let _scope = rt::scoped(SubgraphScope::new(Self::graph(this)));
            TFGraph::set_end(Self::graph(this), std::ptr::null_mut::<Node>());
            // Create a nested frame state inside the frame state attached to the
            // call; this will ensure that lazy deoptimizations at this point will
            // still return the result of the Wasm function call.
            let continuation_frame_state = create_js_wasm_call_builtin_continuation_frame_state(
                Self::jsgraph(this),
                call_node.base.base.context().to_node_ptr(),
                call_node.base.base.frame_state().base.base.to_node_ptr(),
                sig,
            )
            .base
            .base
            .to_node_ptr();
            // All the nodes inserted by the inlined subgraph will have
            // id >= subgraph_min_node_id. We use this later to avoid wire nodes that
            // are not inserted by the inlinee but were already part of the graph to the
            // surrounding exception handler, if present.
            subgraph_min_node_id = TFGraph::node_count(Self::graph(this));
            let internal_function = DirectHandle::<WasmInternalFunction>::from_handle(
                JSWasmCallParameters::internal_function(wasm_call_params),
            );
            let implicit_arg = Handle::<TrustedObject>::from_handle::<Union<WasmTrustedInstanceData, WasmImportData>>(
                JSHeapBroker::canonical_persistent_handle_union::<Union<WasmTrustedInstanceData, WasmImportData>>(
                    Self::broker(this),
                    WasmInternalFunction::implicit_arg(internal_function.arrow().arrow().arrow()),
                ),
            );
            build_inlined_js_to_wasm_wrapper(
                TFGraph::zone(Self::graph(this)),
                Self::jsgraph(this) as *mut MachineGraph,
                sig,
                Self::isolate(this),
                continuation_frame_state,
                implicit_arg,
                WasmInternalFunction::call_target(internal_function.arrow().arrow().arrow()),
            );
            // Extract the inlinee start/end nodes.
            wrapper_start_node = TFGraph::start(Self::graph(this));
            wrapper_end_node = TFGraph::end(Self::graph(this));
        }
        let start = StartNode::new(wrapper_start_node);
        let mut exception_target: *mut Node = std::ptr::null_mut::<Node>();
        NodeProperties::is_exceptional_call(node, &raw mut exception_target);
        // If we are inlining into a surrounding exception handler, we collect all
        // potentially throwing nodes within the inlinee that are not handled locally
        // by the inlinee itself. They are later wired into the surrounding handler.
        let mut uncaught_subcalls = ZoneVector::<*mut Node>::new((*this).local_zone);
        if !exception_target.is_null() {
            // Find all uncaught 'calls' in the inlinee.
            rt::local!(
                inlined_nodes =
                    AllNodes::construct_with_end((*this).local_zone, wrapper_end_node, Self::graph(this), true)
            );
            for subnode in rt::values(
                ZoneVector::<*mut Node>::begin(&raw mut (*inlined_nodes).reachable),
                ZoneVector::<*mut Node>::end(&raw mut (*inlined_nodes).reachable),
            ) {
                // Ignore nodes that are not part of the inlinee.
                if (Node::id(subnode) as usize) < subgraph_min_node_id {
                    continue;
                }
                // Every possibly throwing node should get {if_success} and {if_exception}
                // projections, unless there already is local exception handling.
                if Operator::has_property(Node::op(subnode), OperatorProperty::NoThrow) {
                    continue;
                }
                if !NodeProperties::is_exceptional_call(subnode, std::ptr::null_mut::<*mut Node>()) {
                    ZoneVector::<*mut Node>::push_back(&raw mut uncaught_subcalls, &raw const subnode);
                }
            }
        }
        // Search in inlined nodes for call to inline wasm.
        // Note: We can only inline wasm functions of a single wasm module into any
        // given JavaScript function (due to the WasmGCLowering being dependent on
        // module-specific type indices).
        let mut wasm_fct_call: *mut Node = std::ptr::null_mut::<Node>();
        if inline_result.can_inline_body {
            rt::local!(
                inlined_nodes =
                    AllNodes::construct_with_end((*this).local_zone, wrapper_end_node, Self::graph(this), true)
            );
            for subnode in rt::values(
                ZoneVector::<*mut Node>::begin(&raw mut (*inlined_nodes).reachable),
                ZoneVector::<*mut Node>::end(&raw mut (*inlined_nodes).reachable),
            ) {
                // Ignore nodes that are not part of the inlinee.
                if (Node::id(subnode) as usize) < subgraph_min_node_id {
                    continue;
                }
                if matches!(Node::opcode(subnode), IrOpcodeValue::Call)
                    && CallDescriptor::is_any_wasm_function_call(call_descriptor_of(Node::op(subnode)))
                {
                    wasm_fct_call = subnode;
                    break;
                }
            }
        }
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let new_target = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        // Inline the wasm wrapper.
        let r = Self::inline_js_wasm_call(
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
            Self::inline_wasm_function(
                this,
                wasm_fct_call,
                inline_result.body_start,
                inline_result.body_end,
                call_node.base.base.frame_state().base.base.to_node_ptr(),
                JSWasmCallParameters::shared_fct_info(wasm_call_params),
                JSWasmCallNode::argument_count(&raw const call_node),
                context,
            );
        }
        r
    }

    pub unsafe fn inline_wasm_function(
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
        let control = NodeProperties::get_control_input(call, 0);
        let mut effect = NodeProperties::get_effect_input(call, 0);
        // Add checkpoint with artificial Framestate for inlined wasm function.
        // Treat the call as having no arguments. The arguments are not needed for
        // stack trace creation and it costs runtime to save them at the checkpoint.
        argument_count = 0;
        // We do not have a proper callee JSFunction object.
        let callee = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        let frame_state_inside = Self::create_artificial_frame_state(
            this,
            call,
            FrameState::new(frame_state),
            argument_count,
            FrameStateType::WasmInlinedIntoJS,
            shared_fct_info,
            OptionalRef::<BytecodeArrayRef>::new(),
            context,
            callee,
        )
        .base
        .base
        .to_node_ptr();
        let check_point = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::checkpoint(Self::common(this)),
            frame_state_inside,
            effect,
            control,
        );
        effect = check_point;
        let range = Node::use_edges(inlinee_start);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let mut edge = begin.deref();
                let use_ = edge.from();
                if use_.is_null() {
                    break 'next;
                }
                match Node::opcode(use_) {
                    IrOpcodeValue::Parameter => {
                        // Index 0 is the callee node.
                        let index: i32 = 1i32.wrapping_add(parameter_index_of(Node::op(use_)));
                        let arg = NodeProperties::get_value_input(call, index);
                        AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, use_, arg);
                    }
                    _ => {
                        if NodeProperties::is_effect_edge(edge) {
                            Edge::update_to(&raw mut edge, effect);
                        } else if NodeProperties::is_control_edge(edge) {
                            // Projections pointing to the inlinee start are floating
                            // control. They should point to the graph's start.
                            Edge::update_to(
                                &raw mut edge,
                                if matches!(Node::opcode(use_), IrOpcodeValue::Projection) {
                                    TFGraph::start(Self::graph(this))
                                } else {
                                    control
                                },
                            );
                        } else {
                            unreachable!();
                        }
                        AdvancedReducer::revisit(this as *mut AdvancedReducer, edge.from());
                    }
                }
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        // 2) Handle all graph terminators for the callee.
        // Special case here: There is only one call terminator.
        let terminator = Node::inputs(inlinee_end).begin().deref();
        Node::kill(inlinee_end);
        // 3) Rewire unhandled calls to the handler.
        // This is not supported yet resulting in exceptional calls being treated
        // as non-inlineable.
        // 4) Handle return values.
        let return_values = Node::input_count(terminator);
        // Subtract effect, control and drop count.
        let return_count = return_values.wrapping_sub(3);
        let effect_output = Node::input_at(terminator, return_count.wrapping_add(1));
        let control_output = Node::input_at(terminator, return_count.wrapping_add(2));
        let range_2 = Node::use_edges(call);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let use_edge = begin_2.deref();
            if NodeProperties::is_value_edge(use_edge) {
                let use_ = use_edge.from();
                // There is at most one value edge.
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    use_,
                    if return_count == 1 {
                        Node::input_at(terminator, 1)
                    } else {
                        JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr()
                    },
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
            }
            UseEdgesIterator::inc(&raw mut begin_2);
        }
        // All value inputs are replaced by the above loop, so it is ok to use
        // Dead() as a dummy for value replacement.
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            call,
            MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph),
            effect_output,
            control_output,
        );
    }

    /// Can be used by inlining heuristics or by testing code directly, without
    /// using the above generic reducer interface of the inlining machinery.
    pub unsafe fn reduce_js_call(this: *mut Self, node: *mut Node) -> Reduction {
        let call = JSCallAccessor::new(node);
        if Node::input_count(node) > Code::MAX_ARGUMENTS - 10 {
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
        let shared_info = Self::determine_call_target(this, node);
        if !shared_info.has_value() {
            return Reducer::no_change();
        }
        let outer_shared_info = make_ref_handle::<SharedFunctionInfo, SharedFunctionInfoRef>(
            Self::broker(this),
            OptimizedCompilationInfo::shared_info((*this).info),
        );
        let inlineability = SharedFunctionInfoRef::get_inlineability(
            ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(&mut shared_info.arrow()),
            CodeKind::TURBOFAN_JS,
            Self::broker(this),
        );
        if !matches!(inlineability, SharedFunctionInfoInlineability::IsInlineable) {
            // The function is no longer inlineable. The only way this can happen is if
            // the function had its optimization disabled in the meantime, e.g. because
            // another optimization job failed too often.
            let _cmp = cmp_eq_impl_shared_function_info_inlineability(
                inlineability,
                any_of::<SharedFunctionInfoInlineability>::new(
                    &SharedFunctionInfoInlineability::HasOptimizationDisabled,
                    &SharedFunctionInfoInlineability::MayContainBreakPoints,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"inlineability == turboshaft::any_of(SharedFunctionInfo::kHasOptimizationDisabled, SharedFunctionInfo::kMayContainBreakPoints)");
            if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    shl::<StdoutStream, 2>(
                        shl::<StdoutStream, 70>(
                            shl_shared_function_info_ref(
                                shl::<StdoutStream, 7>(
                                    shl_shared_function_info_ref(
                                        shl::<StdoutStream, 14>(t.live(), rt::literal(b"Not inlining \0")),
                                        shared_info.deref(),
                                    ),
                                    rt::literal(b" into \0"),
                                ),
                                outer_shared_info,
                            ),
                            rt::literal(b" because it had its optimization disabled or may contain breakpoints.\0"),
                        ),
                        rt::literal(b"\n\0"),
                    );
                }
            }
            return Reducer::no_change();
        }
        // NOTE: Even though we bailout in the HasOptimizationDisabled case above, we
        // won't notice if the function's optimization is disabled after this point.

        // Constructor must be constructable.
        if matches!(Node::opcode(node), IrOpcodeValue::JSConstruct)
            && !is_constructable(SharedFunctionInfoRef::kind(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                &mut shared_info.arrow(),
            )))
        {
            if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    shl::<StdoutStream, 2>(
                        shl::<StdoutStream, 43>(
                            shl_shared_function_info_ref(
                                shl::<StdoutStream, 7>(
                                    shl_shared_function_info_ref(
                                        shl::<StdoutStream, 14>(t.live(), rt::literal(b"Not inlining \0")),
                                        shared_info.deref(),
                                    ),
                                    rt::literal(b" into \0"),
                                ),
                                outer_shared_info,
                            ),
                            rt::literal(b" because constructor is not constructable.\0"),
                        ),
                        rt::literal(b"\n\0"),
                    );
                }
            }
            return Reducer::no_change();
        }
        // Class constructors are callable, but [[Call]] will raise an exception.
        // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
        if matches!(Node::opcode(node), IrOpcodeValue::JSCall)
            && is_class_constructor(SharedFunctionInfoRef::kind(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                &mut shared_info.arrow(),
            )))
        {
            if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    shl::<StdoutStream, 2>(
                        shl::<StdoutStream, 40>(
                            shl_shared_function_info_ref(
                                shl::<StdoutStream, 7>(
                                    shl_shared_function_info_ref(
                                        shl::<StdoutStream, 14>(t.live(), rt::literal(b"Not inlining \0")),
                                        shared_info.deref(),
                                    ),
                                    rt::literal(b" into \0"),
                                ),
                                outer_shared_info,
                            ),
                            rt::literal(b" because callee is a class constructor.\0"),
                        ),
                        rt::literal(b"\n\0"),
                    );
                }
            }
            return Reducer::no_change();
        }
        // To ensure inlining always terminates, we have an upper limit on inlining
        // the nested calls.
        let mut nesting_level: i32 = 0;
        let mut frame_state = call.frame_state().base.base.to_node_ptr();
        while matches!(Node::opcode(frame_state), IrOpcodeValue::FrameState) {
            nesting_level = nesting_level.wrapping_add(1);
            if nesting_level > MAX_DEPTH_FOR_INLINING {
                if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        shl::<StdoutStream, 2>(
                            shl::<StdoutStream, 68>(
                                shl_shared_function_info_ref(
                                    shl::<StdoutStream, 7>(
                                        shl_shared_function_info_ref(
                                            shl::<StdoutStream, 14>(t.live(), rt::literal(b"Not inlining \0")),
                                            shared_info.deref(),
                                        ),
                                        rt::literal(b" into \0"),
                                    ),
                                    outer_shared_info,
                                ),
                                rt::literal(b" because call has exceeded the maximum depth for function inlining.\0"),
                            ),
                            rt::literal(b"\n\0"),
                        );
                    }
                }
                return Reducer::no_change();
            }
            frame_state = FrameState::new(frame_state).outer_frame_state();
        }
        let mut exception_target: *mut Node = std::ptr::null_mut::<Node>();
        NodeProperties::is_exceptional_call(node, &raw mut exception_target);
        // JSInliningHeuristic has already filtered candidates without a BytecodeArray
        // based on SharedFunctionInfoRef::get_inlineability. For the inlineable ones
        // (IsInlineable), the broker holds a reference to the bytecode array, which
        // prevents it from getting flushed.  Therefore, the following check should
        // always hold true.
        check!(
            SharedFunctionInfoRef::is_compiled(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                &mut shared_info.arrow()
            )),
            c"shared_info->is_compiled()"
        );
        if OptimizedCompilationInfo::source_positions((*this).info)
            && !SharedFunctionInfo::are_source_positions_available::<LocalIsolate>(
                SharedFunctionInfoRef::object(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                    &mut shared_info.arrow(),
                ))
                .arrow()
                .arrow(),
                JSHeapBroker::local_isolate_or_isolate(Self::broker(this)),
            )
        {
            // This case is expected to be very rare, since we generate source
            // positions for all functions when debugging or profiling are turned
            // on (see Isolate::needs_detailed_optimized_code_line_info). Source
            // positions should only be missing here if there is a race between 1)
            // enabling/disabling the debugger/profiler, and 2) this compile job.
            // In that case, we simply don't inline.
            if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    shl::<StdoutStream, 2>(
                        shl::<StdoutStream, 39>(
                            shl_shared_function_info_ref(
                                shl::<StdoutStream, 7>(
                                    shl_shared_function_info_ref(
                                        shl::<StdoutStream, 14>(t.live(), rt::literal(b"Not inlining \0")),
                                        shared_info.deref(),
                                    ),
                                    rt::literal(b" into \0"),
                                ),
                                outer_shared_info,
                            ),
                            rt::literal(b" because source positions are missing.\0"),
                        ),
                        rt::literal(b"\n\0"),
                    );
                }
            }
            return Reducer::no_change();
        }
        // Determine the target's feedback vector and its context.
        let mut context = std::ptr::null_mut::<Node>();
        let feedback_cell = Self::determine_call_context(this, node, &raw mut context);
        if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 2>(
                    shl_2::<StdoutStream, *const i8, CharTraitsI8>(
                        shl_shared_function_info_ref(
                            shl::<StdoutStream, 7>(
                                shl_shared_function_info_ref(
                                    shl::<StdoutStream, 10>(t.live(), rt::literal(b"Inlining \0")),
                                    shared_info.deref(),
                                ),
                                rt::literal(b" into \0"),
                            ),
                            outer_shared_info,
                        ),
                        if !exception_target.is_null() { c" (inside try-block)".as_ptr() } else { rt::EMPTY.as_ptr() },
                    ),
                    rt::literal(b"\n\0"),
                );
            }
        }
        // ----------------------------------------------------------------
        // After this point, we've made a decision to inline this function.
        // We shall not bailout from inlining if we got here.

        let bytecode_array = SharedFunctionInfoRef::get_bytecode_array(
            ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(&mut shared_info.arrow()),
            Self::broker(this),
        );
        // Remember that we inlined this function.
        let inlining_id = OptimizedCompilationInfo::add_inlined_function(
            (*this).info,
            SharedFunctionInfoRef::object(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                &mut shared_info.arrow(),
            )),
            BytecodeArrayRef::object(&raw const bytecode_array),
            SourcePositionTable::get_source_position((*this).source_positions, node),
        );
        if (*V8_FLAGS.p()).profile_guided_optimization.to_bool()
            && FeedbackCellRef::feedback_vector(&raw const feedback_cell, Self::broker(this)).has_value()
            && FeedbackVector::invocation_count_before_stable_with_relaxed_load_tag(
                FeedbackVectorRef::object(
                    &FeedbackCellRef::feedback_vector(&raw const feedback_cell, Self::broker(this)).value(),
                )
                .arrow()
                .arrow(),
                RELAXED_LOAD,
            ) as i32
                > (*V8_FLAGS.p()).invocation_count_for_early_optimization.to_i32()
        {
            OptimizedCompilationInfo::set_could_not_inline_all_candidates((*this).info);
        }
        // Create the subgraph for the inlinee.
        let start_node: *mut Node;
        let end: *mut Node;
        {
            // Run the BytecodeGraphBuilder to create the subgraph.
            let _scope = rt::scoped(SubgraphScope::new(Self::graph(this)));
            let mut flags = FlagsBytecodeGraphBuilderFlag::from_flag(
                bytecode_graph_builder_flag::SKIP_FIRST_STACK_AND_TIERUP_CHECK,
            );
            if OptimizedCompilationInfo::analyze_environment_liveness((*this).info) {
                FlagsBytecodeGraphBuilderFlag::bitor_assign(
                    &raw mut flags,
                    bytecode_graph_builder_flag::ANALYZE_ENVIRONMENT_LIVENESS,
                );
            }
            if OptimizedCompilationInfo::bailout_on_uninitialized((*this).info) {
                FlagsBytecodeGraphBuilderFlag::bitor_assign(
                    &raw mut flags,
                    bytecode_graph_builder_flag::BAILOUT_ON_UNINITIALIZED,
                );
            }
            let frequency = *call.frequency();
            build_graph_from_bytecode(
                Self::broker(this),
                Self::zone(this),
                shared_info.deref(),
                bytecode_array,
                feedback_cell,
                BytecodeOffset::none(),
                Self::jsgraph(this),
                &raw const frequency,
                (*this).source_positions,
                (*this).node_origins,
                inlining_id,
                OptimizedCompilationInfo::code_kind((*this).info),
                flags,
                OptimizedCompilationInfo::tick_counter((*this).info),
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
        let mut uncaught_subcalls = ZoneVector::<*mut Node>::new((*this).local_zone);
        if !exception_target.is_null() {
            // Find all uncaught 'calls' in the inlinee.
            rt::local!(inlined_nodes = AllNodes::construct_with_end((*this).local_zone, end, Self::graph(this), true));
            for subnode in rt::values(
                ZoneVector::<*mut Node>::begin(&raw mut (*inlined_nodes).reachable),
                ZoneVector::<*mut Node>::end(&raw mut (*inlined_nodes).reachable),
            ) {
                // Every possibly throwing node should get {if_success} and {if_exception}
                // projections, unless there already is local exception handling.
                if Operator::has_property(Node::op(subnode), OperatorProperty::NoThrow) {
                    continue;
                }
                if !NodeProperties::is_exceptional_call(subnode, std::ptr::null_mut::<*mut Node>()) {
                    ZoneVector::<*mut Node>::push_back(&raw mut uncaught_subcalls, &raw const subnode);
                }
            }
        }
        let mut frame_state = call.frame_state();
        let mut new_target = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        // Inline {JSConstruct} requires some additional magic.
        if matches!(Node::opcode(node), IrOpcodeValue::JSConstruct) {
            let n = JSConstructNodeBaseVtable::<1004>::new(node);
            new_target = JSConstructNodeBaseVtable::<1004>::new_target(&raw const n).to_node_ptr();
            // Insert nodes around the call that model the behavior required for a
            // constructor dispatch (allocate implicit receiver and check return value).
            // This models the behavior usually accomplished by our {JSConstructStub}.
            // Note that the context has to be the callers context (input to call node).
            // Also note that by splitting off the {JSCreate} piece of the constructor
            // call, we create an observable deoptimization point after the receiver
            // instantiation but before the invocation (i.e. inside {JSConstructStub}
            // where execution continues at {construct_stub_create_deopt_pc_offset}).
            let mut receiver = JSGraph::tdz_hole_constant(Self::jsgraph(this)).to_node_ptr(); // Implicit receiver.
            let caller_context = NodeProperties::get_context_input(node);
            if needs_implicit_receiver(shared_info.deref()) {
                let mut effect = n.base.base.effect();
                let control = n.base.base.control();
                let m = HeapObjectMatcherImpl::new(new_target);
                let frame_state_inside: *mut Node = if ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
                    && ObjectRef::is_js_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base)
                {
                    // If {new_target} is a JSFunction, then we cannot deopt in the
                    // new_object call. Therefore we do not need the artificial frame state.
                    frame_state.base.base.to_node_ptr()
                } else {
                    Self::create_artificial_frame_state(
                        this,
                        node,
                        frame_state,
                        JSConstructNodeBaseVtable::<1004>::argument_count(&raw const n),
                        FrameStateType::ConstructCreateStub,
                        shared_info.deref(),
                        OptionalRef::<BytecodeArrayRef>::from_ref_bytecode_array_ref(bytecode_array),
                        caller_context,
                        std::ptr::null_mut::<Node>(),
                    )
                    .base
                    .base
                    .to_node_ptr()
                };
                let create = TFGraph::new_node_node_node_node(
                    Self::graph(this),
                    JSOperatorBuilder::create(Self::javascript(this)),
                    call.target(),
                    new_target,
                    caller_context,
                    frame_state_inside,
                    effect,
                    control,
                );
                ZoneVector::<*mut Node>::push_back(&raw mut uncaught_subcalls, &raw const create); // Adds {if_success} & {if_exception}.
                NodeProperties::replace_control_input(node, create, 0);
                NodeProperties::replace_effect_input(node, create, 0);
                // Placeholder to hold {node}'s value dependencies while {node} is
                // replaced.
                let dummy = TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::dead(Self::common(this)));
                NodeProperties::replace_uses(node, dummy, node, node, node);
                // Insert a check of the return value to determine whether the return
                // value or the implicit receiver should be selected as a result of the
                // call.
                let check = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::object_is_receiver(Self::simplified(this)),
                    node,
                );
                let result = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::select(
                        Self::common(this),
                        MachineRepresentation::Tagged,
                        BranchHint::None,
                        BranchSemantics::Unspecified,
                    ),
                    check,
                    node,
                    create,
                );
                receiver = create; // The implicit receiver.
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    dummy,
                    result,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
            } else if is_derived_constructor(SharedFunctionInfoRef::kind(
                ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(&mut shared_info.arrow()),
            )) {
                let node_success = NodeProperties::find_successful_control_projection(node);
                let is_receiver = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::object_is_receiver(Self::simplified(this)),
                    node,
                );
                let branch_is_receiver = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
                    is_receiver,
                    node_success,
                );
                let branch_is_receiver_true = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_true(Self::common(this)),
                    branch_is_receiver,
                );
                let mut branch_is_receiver_false = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_false(Self::common(this)),
                    branch_is_receiver,
                );
                branch_is_receiver_false = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    JSOperatorBuilder::call_runtime(
                        Self::javascript(this),
                        FunctionId::ThrowConstructorReturnedNonObject,
                    ),
                    caller_context,
                    NodeProperties::get_frame_state_input(node),
                    node,
                    branch_is_receiver_false,
                );
                ZoneVector::<*mut Node>::push_back(&raw mut uncaught_subcalls, &raw const branch_is_receiver_false);
                branch_is_receiver_false = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::throw(Self::common(this)),
                    branch_is_receiver_false,
                    branch_is_receiver_false,
                );
                AdvancedReducer::merge_control_to_end(
                    this as *mut AdvancedReducer,
                    Self::graph(this),
                    Self::common(this),
                    branch_is_receiver_false,
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node_success,
                    node_success,
                    node_success,
                    branch_is_receiver_true,
                );
                // Fix input destroyed by the above {replace_with_value} call.
                NodeProperties::replace_control_input(branch_is_receiver, node_success, 0);
            }
            Node::replace_input(node, JSCallNodeBaseVtable::<997>::receiver_index(), receiver);
            // Insert a construct stub frame into the chain of frame states. This will
            // reconstruct the proper frame when deoptimizing within the constructor.
            frame_state = Self::create_artificial_frame_state(
                this,
                node,
                frame_state,
                0,
                FrameStateType::ConstructInvokeStub,
                shared_info.deref(),
                OptionalRef::<BytecodeArrayRef>::from_ref_bytecode_array_ref(bytecode_array),
                caller_context,
                std::ptr::null_mut::<Node>(),
            );
        }
        // Insert a JSConvertReceiver node for sloppy callees. Note that the context
        // passed into this node has to be the callees context (loaded above).
        if matches!(Node::opcode(node), IrOpcodeValue::JSCall)
            && is_sloppy(SharedFunctionInfoRef::language_mode(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                &mut shared_info.arrow(),
            )))
            && !SharedFunctionInfoRef::native(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                &mut shared_info.arrow(),
            ))
        {
            let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
            if NodeProperties::can_be_primitive(Self::broker(this), call.receiver(), effect) {
                let p = call_parameters_of(Node::op(node));
                let global_proxy = JSGraph::constant_no_hole_object_ref(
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
                let mut receiver = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_node_node_effect_3(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::convert_receiver(
                            Self::simplified(this),
                            CallParameters::convert_mode(p),
                        ),
                        call.receiver(),
                        JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            JSHeapBroker::target_native_context(Self::broker(this)).base.base.base,
                            Self::broker(this),
                        ),
                        global_proxy,
                        effect,
                        start,
                    ),
                );
                NodeProperties::replace_value_input(node, receiver, JSCallNodeBaseVtable::<997>::receiver_index());
                NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
            }
        }
        // Insert inlined extra arguments if required. The callees formal parameter
        // count have to match the number of arguments passed to the call.
        let parameter_count = BytecodeArrayRef::parameter_count_without_receiver(&raw const bytecode_array) as i32;
        if call.argument_count() != parameter_count {
            frame_state = Self::create_artificial_frame_state(
                this,
                node,
                frame_state,
                call.argument_count(),
                FrameStateType::InlinedExtraArguments,
                shared_info.deref(),
                OptionalRef::<BytecodeArrayRef>::from_ref_bytecode_array_ref(bytecode_array),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
        }
        Self::inline_call(
            this,
            node,
            new_target,
            context,
            frame_state.base.base.to_node_ptr(),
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
