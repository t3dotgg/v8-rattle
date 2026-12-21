// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-inlining-heuristic.cc, src/compiler/js-inlining-heuristic.h

use std::ptr;
use crate::lib::ostream::{ostream, print_str, shl, shl_2, shl_3, shl_4};
use crate::lib::set::{SetJSInliningHeuristicCandidate, SetU32ZoneAllocator};
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::tuple::tuple_2;
use crate::src::base::logging::{check, check_implies};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::heap_refs;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, FrameState};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTableScope};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::FrameStateType;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    FeedbackCellRef, FeedbackVectorRef, JSFunctionRef, OptionalBytecodeArrayRef, OptionalJSFunctionRef,
    OptionalSharedFunctionInfoRef, SharedFunctionInfoRef, print_object_ref,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_inlining::JSInliner;
use crate::src::compiler::js_operator::{
    CallFrequency, JSCallOrConstructNode, JSConstructNode, JSCreateClosureNode, call_parameters_of,
    construct_parameters_of, print_call_frequency,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::HeapObjectMatcher;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{OpEqualToF64, OpHashF64, Operator, op_parameter};
use crate::src::compiler::simplified_operator::{SimplifiedOperatorBuilder, feedback_cell_of, field_access_of};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turboshaft::utils::{any_of, eq};
use crate::src::copies::lib::ostream::{
    endl_plain, shl_feedback_cell_ref, shl_feedback_vector_ref, shl_shared_function_info_ref,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::init::v8::V8;
use crate::src::numbers::conversions::is_smi_double;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoInlineability};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneSetJSInliningHeuristicCandidate, ZoneSetU32};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliningHeuristic {
    pub base: AdvancedReducer,
    pub inliner: JSInliner,
    pub candidates: ZoneSetJSInliningHeuristicCandidate,
    pub seen: ZoneSetU32,
    pub source_positions: Ptr<SourcePositionTable>,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub info: Ptr<OptimizedCompilationInfo>,
    pub total_inlined_bytecode_size: i32,
    pub total_ignored_bytecode_size: i32,
    pub mode: JSInliningHeuristicMode,
    pub max_inlined_bytecode_size_cumulative: i32,
    pub max_inlined_bytecode_size_absolute: i32,
    pub max_inlined_bytecode_size_small_total: i32,
}

rt::derives!(JSInliningHeuristic, base: AdvancedReducer);

impl JSInliningHeuristic {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.seen.destroy();
        self.candidates.destroy();
        self.inliner.destroy();
        AdvancedReducer::destroy(self);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSInliningHeuristicMode {
    /// Inline JS calls only.
    JSOnly,
    /// Inline wasm wrappers only.
    WasmWrappersOnly,
    /// Inline wasm wrappers and (if supported) whole wasm
    /// functions.
    WasmFullInlining,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliningHeuristicCandidate {
    pub functions: [OptionalJSFunctionRef; JSInliningHeuristic::MAX_CALL_POLYMORPHISM as usize],
    /// In the case of polymorphic inlining, this tells if each of the
    /// functions could be inlined.
    pub can_inline_function: [bool; JSInliningHeuristic::MAX_CALL_POLYMORPHISM as usize],
    /// Strong references to bytecode to ensure it is not flushed from SFI
    /// while choosing inlining candidates.
    pub bytecode: [OptionalBytecodeArrayRef; JSInliningHeuristic::MAX_CALL_POLYMORPHISM as usize],
    /// TODO(2206): For now polymorphic inlining is treated orthogonally to
    /// inlining based on SharedFunctionInfo. This should be unified and the
    /// above array should be switched to SharedFunctionInfo instead. Currently
    /// we use {num_functions == 1 && functions[0].is_null()} as an indicator.
    pub shared_info: OptionalSharedFunctionInfoRef,
    pub num_functions: i32,
    /// The call site at which to inline.
    pub node: Ptr<Node>,
    /// Relative frequency of this call site.
    pub frequency: CallFrequency,
    pub total_size: i32,
    pub own_size: i32,
    pub has_heapnumber_params: bool,
}

/// Comparator for candidates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CandidateCompare {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InlineMode {
    Normal,
    /// Does not count for the regular budget.
    SmallFunction,
    /// Polymorphic calls only, see {dispatch_candidate}.
    DispatchOnly,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StateCloneMode {
    CloneState,
    ChangeInPlace,
}

impl JSInliningHeuristic {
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
        mode: JSInliningHeuristicMode,
        wasm_native_module: Ptr<NativeModule>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(JS_INLINING_HEURISTIC_VTABLE));
        self.inliner.construct(
            editor,
            local_zone,
            info,
            jsgraph,
            broker,
            source_positions,
            node_origins,
            wasm_native_module,
            matches!(mode, JSInliningHeuristicMode::WasmFullInlining),
        );
        self.candidates.construct(local_zone);
        self.seen.construct(local_zone);
        self.m().source_positions = source_positions;
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
        self.m().info = info;
        self.m().total_inlined_bytecode_size = 0;
        self.m().total_ignored_bytecode_size = 0;
        self.m().mode = mode;
        self.m().max_inlined_bytecode_size_cumulative = Self::max_inlined_bytecode_size_cumulative();
        self.m().max_inlined_bytecode_size_absolute = V8_FLAGS.max_inlined_bytecode_size_absolute.to_value();
        self.m().max_inlined_bytecode_size_small_total = V8_FLAGS.max_inlined_bytecode_size_small_total.to_value();
        rt::dcheck!(
            matches!(mode, JSInliningHeuristicMode::WasmWrappersOnly | JSInliningHeuristicMode::WasmFullInlining)
                == !wasm_native_module.is_null()
        );
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"JSInliningHeuristic".p() }

    #[inline]
    pub unsafe fn total_inlined_bytecode_size(&self) -> i32 {
        self.total_inlined_bytecode_size.wrapping_add(self.total_ignored_bytecode_size)
    }

    /// This limit currently matches what the old compiler did. We may want to
    /// re-evaluate and come up with a proper limit for TurboFan.
    pub const MAX_CALL_POLYMORPHISM: i32 = 4;
}

impl JSInliningHeuristicCandidate {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            functions: {
                let mut v = rt::room!([OptionalJSFunctionRef; 4]);
                rt::construct_array(v.p().cast::<OptionalJSFunctionRef>(), rt::len(v.p()), |e_2| {
                    *e_2.m() = OptionalJSFunctionRef::new()
                });
                v
            },
            can_inline_function: [false; JSInliningHeuristic::MAX_CALL_POLYMORPHISM as usize],
            bytecode: {
                let mut v = rt::room!([OptionalBytecodeArrayRef; 4]);
                rt::construct_array(v.p().cast::<OptionalBytecodeArrayRef>(), rt::len(v.p()), |e_4| {
                    *e_4.m() = OptionalBytecodeArrayRef::new()
                });
                v
            },
            shared_info: OptionalSharedFunctionInfoRef::new(),
            num_functions: 0,
            node: Ptr::null(),
            frequency: CallFrequency::new(),
            total_size: 0,
            own_size: 0,
            has_heapnumber_params: false,
        }
    }
}

impl JSInliningHeuristic {
    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    /// TODO(neis): Make heap broker a component of JSGraph?
    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn mode(&self) -> JSInliningHeuristicMode { self.mode }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliningHeuristicVtable {
    pub destroy: unsafe fn(*mut JSInliningHeuristic),
    pub delete: unsafe fn(*mut JSInliningHeuristic),
    pub reducer_name: unsafe fn(*const JSInliningHeuristic) -> *const i8,
    pub finalize: unsafe fn(*mut JSInliningHeuristic),
    pub reduce: unsafe fn(*mut JSInliningHeuristic, *mut Node) -> Reduction,
}

impl rt::Destroy for JSInliningHeuristic {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSInliningHeuristic) { JSInliningHeuristic::destroy(&*this) }
}

pub static JS_INLINING_HEURISTIC_VTABLE: rt::Const<(rt::VTable<JSInliningHeuristicVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSInliningHeuristicVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { (*p0).finalize() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
        },
    },));

/// How many copies of {shared} the code at {frame_state} is in: one if it
/// belongs to {shared} itself, and one more for each copy that this one is
/// inlined into.
pub unsafe fn count_copies(mut frame_state: FrameState, shared: SharedFunctionInfoRef) -> i32 {
    let mut count: i32 = 0;
    loop {
        let info = frame_state.frame_state_info();
        let mut frame_shared_info = Handle_2::<SharedFunctionInfo>::new();
        if matches!(info.type_(), FrameStateType::UnoptimizedFunction)
            && info.shared_info().to_handle(frame_shared_info.p())
            && {
                let a = shared.object();
                frame_shared_info.equals(a)
            }
        {
            count = count.wrapping_add(1);
        }
        let outer = frame_state.outer_frame_state();
        if !matches!(outer.opcode(), IrOpcodeValue::FrameState) {
            return count;
        }
        frame_state = FrameState::new(outer);
    }
}

/// Whether the function that contains the call {node} calls itself repeatedly.
pub unsafe fn caller_calls_itself_repeatedly(broker: Ptr<JSHeapBroker>, node: Ptr<Node>) -> bool {
    let feedback: Ptr<FeedbackSource> = if matches!(node.opcode(), IrOpcodeValue::JSCall) {
        call_parameters_of(node.op()).feedback()
    } else {
        construct_parameters_of(node.op()).feedback()
    };
    feedback.is_valid()
        && make_ref_handle::<_, FeedbackVectorRef>(broker, feedback.vector).calls_itself_repeatedly(broker)
}

pub unsafe fn is_small(size: i32) -> bool { size <= V8_FLAGS.max_inlined_bytecode_size_small.to_value() }

pub unsafe fn is_small_with_heap_number_param(size: i32) -> bool {
    size <= V8_FLAGS.max_inlined_bytecode_size_small_with_heapnum_in_out.to_value()
}

pub unsafe fn has_number_inputs_and_outputs(opcode: IrOpcodeValue) -> bool {
    match opcode {
        IrOpcodeValue::SpeculativeNumberAdd
        | IrOpcodeValue::SpeculativeNumberSubtract
        | IrOpcodeValue::SpeculativeNumberMultiply
        | IrOpcodeValue::SpeculativeNumberPow
        | IrOpcodeValue::SpeculativeNumberDivide
        | IrOpcodeValue::SpeculativeNumberModulus
        | IrOpcodeValue::SpeculativeNumberBitwiseAnd
        | IrOpcodeValue::SpeculativeNumberBitwiseOr
        | IrOpcodeValue::SpeculativeNumberBitwiseXor
        | IrOpcodeValue::SpeculativeNumberShiftLeft
        | IrOpcodeValue::SpeculativeNumberShiftRight
        | IrOpcodeValue::SpeculativeNumberShiftRightLogical
        | IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
        | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract => true,
        _ => false,
    }
}

pub unsafe fn has_heap_number_input_or_output(node: Ptr<Node>) -> bool {
    let input_count = node.input_count();
    for j in 2..input_count {
        let input = node.input_at(j);
        if matches!(input.opcode(), IrOpcodeValue::NumberConstant) {
            let value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(input.op());
            if !is_smi_double(value) {
                return true;
            }
        } else if matches!(input.opcode(), IrOpcodeValue::ChangeFloat64HoleToTagged) {
            return true;
        } else if matches!(input.opcode(), IrOpcodeValue::LoadField)
            && matches!(field_access_of(input.op()).machine_type.representation(), MachineRepresentation::Float64)
        {
            return true;
        } else if has_number_inputs_and_outputs(input.opcode()) {
            return true;
        }
    }
    let range = node.use_edges();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let edge = begin.deref();
            if !NodeProperties::is_value_edge(edge) {
                break 'next;
            }
            if has_number_inputs_and_outputs(edge.from().opcode()) {
                return true;
            }
        }
        begin.inc();
    }
    false
}

pub unsafe fn can_consider_for_inlining(broker: Ptr<JSHeapBroker>, feedback_cell: FeedbackCellRef) -> bool {
    let feedback_vector = feedback_cell.feedback_vector(broker);
    if !feedback_vector.has_value() {
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 35>(
                shl_feedback_cell_ref(shl::<_, 17>(t, Ptr::new(rt::literal(b"Cannot consider \0"))), feedback_cell),
                Ptr::new(rt::literal(b" for inlining (no feedback vector)\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        return false;
    }
    let shared = Ptr::to(&mut feedback_vector.arrow()).arrow().shared_function_info(broker);
    if !shared.has_bytecode_array() {
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 28>(
                shl_shared_function_info_ref(shl::<_, 17>(t, Ptr::new(rt::literal(b"Cannot consider \0"))), shared),
                Ptr::new(rt::literal(b" for inlining (no bytecode)\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        return false;
    }
    // Ensure we have a persistent handle to the bytecode in order to avoid
    // flushing it during the remaining compilation.
    shared.get_bytecode_array(broker);
    // Read feedback vector again in case it got flushed before we were able to
    // prevent flushing above.
    let feedback_vector_again = feedback_cell.feedback_vector(broker);
    if !feedback_vector_again.has_value() {
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 35>(
                shl_shared_function_info_ref(shl::<_, 17>(t, Ptr::new(rt::literal(b"Cannot consider \0"))), shared),
                Ptr::new(rt::literal(b" for inlining (no feedback vector)\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        return false;
    }
    if !Ptr::to(&mut feedback_vector_again.arrow()).arrow().equals(feedback_vector.deref().base.base) {
        // The new feedback vector likely contains lots of uninitialized slots, so
        // it doesn't make much sense to inline this function now.
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 40>(
                shl_shared_function_info_ref(shl::<_, 17>(t, Ptr::new(rt::literal(b"Not considering \0"))), shared),
                Ptr::new(rt::literal(b" for inlining (feedback vector changed)\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        return false;
    }
    let inlineability = shared.get_inlineability(CodeKind::TURBOFAN_JS, broker);
    if !matches!(inlineability, SharedFunctionInfoInlineability::IsInlineable) {
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 2>(
                shl_3(
                    shl::<_, 24>(
                        shl_shared_function_info_ref(
                            shl::<_, 17>(t, Ptr::new(rt::literal(b"Cannot consider \0"))),
                            shared,
                        ),
                        Ptr::new(rt::literal(b" for inlining (reason: \0")),
                    ),
                    inlineability,
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        return false;
    }
    if V8_FLAGS.trace_turbo_inlining.to_value() {
        rt::object!(t = StdoutStream::construct());
        shl_feedback_vector_ref(
            shl::<_, 20>(
                shl_shared_function_info_ref(shl::<_, 13>(t, Ptr::new(rt::literal(b"Considering \0"))), shared),
                Ptr::new(rt::literal(b" for inlining with \0")),
            ),
            feedback_vector.deref(),
        )
        .cast::<ostream>()
        .shl(Some(endl_plain));
    }
    true
}

pub unsafe fn can_consider_for_inlining_js_function_ref(broker: Ptr<JSHeapBroker>, function: JSFunctionRef) -> bool {
    let feedback_cell = function.raw_feedback_cell(broker);
    let result = can_consider_for_inlining(broker, feedback_cell);
    if result {
        check!(
            function.shared(broker).equals(feedback_cell.shared_function_info(broker).value().base.base),
            c"function.shared(broker).equals( feedback_cell.shared_function_info(broker).value())"
        );
    }
    result
}

impl JSInliningHeuristic {
    pub unsafe fn collect_functions(&self, node: Ptr<Node>, functions_size: i32) -> JSInliningHeuristicCandidate {
        rt::dcheck!(0 != functions_size);
        let callee = node.input_at(0);
        let mut out = JSInliningHeuristicCandidate::new();
        out.node = node;
        let m = HeapObjectMatcher::new(callee);
        if m.has_resolved_value() && m.ref_(self.broker()).is_js_function() {
            let function = m.ref_(self.broker()).as_js_function();
            out.functions[0] = OptionalJSFunctionRef::from_ref_js_function_ref(function);
            if can_consider_for_inlining_js_function_ref(self.broker(), function) {
                out.bytecode[0] = OptionalBytecodeArrayRef::from_ref_bytecode_array_ref(
                    function.shared(self.broker()).get_bytecode_array(self.broker()),
                );
                out.num_functions = 1;
                out.has_heapnumber_params = has_heap_number_input_or_output(node);
                return out;
            }
        }
        if m.is_phi() {
            let value_input_count = m.node().op().value_input_count();
            if value_input_count > functions_size {
                out.num_functions = 0;
                return out;
            }
            for n in 0..value_input_count {
                let m2 = HeapObjectMatcher::new(callee.input_at(n));
                if !m2.has_resolved_value() || !m2.ref_(self.broker()).is_js_function() {
                    out.num_functions = 0;
                    return out;
                }
                *out.functions.p().cast::<OptionalJSFunctionRef>().offset(n as isize).m() =
                    OptionalJSFunctionRef::from_ref_js_function_ref(m2.ref_(self.broker()).as_js_function());
                let function = out.functions.p().cast::<OptionalJSFunctionRef>().offset(n as isize).value();
                if can_consider_for_inlining_js_function_ref(self.broker(), function) {
                    *out.bytecode.p().cast::<OptionalBytecodeArrayRef>().offset(n as isize).m() =
                        OptionalBytecodeArrayRef::from_ref_bytecode_array_ref(
                            function.shared(self.broker()).get_bytecode_array(self.broker()),
                        );
                }
            }
            out.num_functions = value_input_count;
            return out;
        }
        if m.is_check_closure() {
            // DCHECK(!out.functions[0].has_value());
            let feedback_cell = make_ref_handle::<_, FeedbackCellRef>(self.broker(), feedback_cell_of(m.op()));
            if can_consider_for_inlining(self.broker(), feedback_cell) {
                out.shared_info = OptionalSharedFunctionInfoRef::from_ref_shared_function_info_ref(
                    feedback_cell.shared_function_info(self.broker()).value(),
                );
                out.bytecode[0] = OptionalBytecodeArrayRef::from_ref_bytecode_array_ref(
                    Ptr::to(&mut out.shared_info.arrow()).arrow().get_bytecode_array(self.broker()),
                );
            }
            out.num_functions = 1;
            return out;
        }
        if m.is_js_create_closure() {
            // DCHECK(!out.functions[0].has_value());
            let n = JSCreateClosureNode::new(callee);
            let feedback_cell = n.get_feedback_cell_ref_checked(self.broker());
            if can_consider_for_inlining(self.broker(), feedback_cell) {
                out.shared_info = OptionalSharedFunctionInfoRef::from_ref_shared_function_info_ref(
                    feedback_cell.shared_function_info(self.broker()).value(),
                );
                out.bytecode[0] = OptionalBytecodeArrayRef::from_ref_bytecode_array_ref(
                    Ptr::to(&mut out.shared_info.arrow()).arrow().get_bytecode_array(self.broker()),
                );
                check!(
                    Ptr::to(&mut out.shared_info.arrow()).arrow().equals(n.shared_info().base.base),
                    c"out.shared_info->equals(n.shared_info())"
                );
            }
            out.num_functions = 1;
            return out;
        }
        out.num_functions = 0;
        out
    }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        if matches!(self.mode(), JSInliningHeuristicMode::WasmWrappersOnly)
            || matches!(self.mode(), JSInliningHeuristicMode::WasmFullInlining)
        {
            if matches!(node.opcode(), IrOpcodeValue::JSWasmCall) {
                return self.inliner.reduce_js_wasm_call(node);
            }
            return Reducer::no_change();
        }
        rt::dcheck!(matches!(self.mode(), JSInliningHeuristicMode::JSOnly));
        if !IrOpcode::is_inlinee_opcode(node.opcode()) {
            return Reducer::no_change();
        }
        // Check if we already saw that {node} before, and if so, just skip it.
        if ne_tree_const_iterator(
            SetU32ZoneAllocator::find_mut(&self.seen, Ptr::to(&mut node.id())),
            SetU32ZoneAllocator::end_mut_2(&self.seen),
        ) {
            return Reducer::no_change();
        }
        // Check if the {node} is an appropriate candidate for inlining.
        let mut candidate = self.collect_functions(node, Self::MAX_CALL_POLYMORPHISM);
        if candidate.num_functions == 0 {
            return Reducer::no_change();
        }
        let mut can_inline_candidate = false;
        let mut candidate_is_small = true;
        let mut copies: i32 = 0;
        candidate.total_size = 0;
        let frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        let frame_info = frame_state.frame_state_info();
        let mut frame_shared_info = Handle_2::<SharedFunctionInfo>::new();
        let mut i: i32 = 0;
        while i < candidate.num_functions {
            'next: {
                if !candidate.bytecode.p().cast::<OptionalBytecodeArrayRef>().offset(i as isize).has_value() {
                    *candidate.can_inline_function.p().cast::<bool>().offset(i as isize).m() = false;
                    break 'next;
                }
                let shared: SharedFunctionInfoRef =
                    if candidate.functions.p().cast::<OptionalJSFunctionRef>().offset(i as isize).has_value() {
                        candidate
                            .functions
                            .p()
                            .cast::<OptionalJSFunctionRef>()
                            .offset(i as isize)
                            .value()
                            .shared(self.broker())
                    } else {
                        candidate.shared_info.value()
                    };
                *candidate.can_inline_function.p().cast::<bool>().offset(i as isize).m() =
                    candidate.bytecode.p().cast::<OptionalBytecodeArrayRef>().offset(i as isize).has_value();
                // Because of concurrent optimization, optimization of the inlining
                // candidate could have been disabled meanwhile.
                // JSInliner will check this again and not actually inline the function in
                // this case.
                check_implies!(*candidate.can_inline_function.p().cast::<bool>().offset(i as isize), shared.is_inlineable(CodeKind::TURBOFAN_JS, self.broker()) || eq(shared.get_inlineability(CodeKind::TURBOFAN_JS, self.broker()), any_of::<tuple_2<Ptr<SharedFunctionInfoInlineability>, Ptr<SharedFunctionInfoInlineability>>>::new(Ptr::to(&mut SharedFunctionInfoInlineability::HasOptimizationDisabled), Ptr::to(&mut SharedFunctionInfoInlineability::MayContainBreakPoints))), c"candidate.can_inline_function[i] implies shared.IsInlineable(CodeKind::TURBOFAN_JS, broker()) || shared.GetInlineability(CodeKind::TURBOFAN_JS, broker()) == turboshaft::any_of(SharedFunctionInfo::kHasOptimizationDisabled, SharedFunctionInfo::kMayContainBreakPoints)");
                // Limit recursion, direct i.e. f() -> f(), or indirect like
                // f() -> g() -> f(). The first two levels save about two thirds of the
                // calls, which is most of the time of a small function, and each further
                // one saves less. Without a limit, the copies would take the whole budget,
                // in f(), in g(), and in every function that calls one of them. A function
                // that calls itself directly and only once, for example to fill in missing
                // arguments, has little to gain. In some cases like tail recursion we may
                // benefit from an additional analysis that converts them to iterative
                // implementations. Though it is not obvious if such an analysis is needed.
                let copies_of_target = count_copies(frame_state, shared);
                copies = copies.max(copies_of_target);
                let is_direct_recursion = frame_info.shared_info().to_handle(frame_shared_info.p()) && {
                    let a = shared.object();
                    frame_shared_info.equals(a)
                };
                if copies_of_target > V8_FLAGS.max_inlined_recursion_depth.to_value()
                    || (is_direct_recursion && !caller_calls_itself_repeatedly(self.broker(), node))
                {
                    if V8_FLAGS.trace_turbo_inlining.to_value() {
                        rt::object!(t = StdoutStream::construct());
                        shl::<_, 32>(
                            shl_4(
                                shl::<_, 2>(
                                    shl_2(
                                        shl::<_, 28>(t, Ptr::new(rt::literal(b"Not considering call site #\0"))),
                                        node.id(),
                                    ),
                                    Ptr::new(rt::literal(b":\0")),
                                ),
                                node.op().mnemonic(),
                            ),
                            Ptr::new(rt::literal(b", because of recursive inlining\0")),
                        )
                        .cast::<ostream>()
                        .shl(Some(endl_plain));
                    }
                    *candidate.can_inline_function.p().cast::<bool>().offset(i as isize).m() = false;
                }
                if *candidate.can_inline_function.p().cast::<bool>().offset(i as isize) {
                    can_inline_candidate = true;
                    let bytecode = candidate.bytecode.p().cast::<OptionalBytecodeArrayRef>().offset(i as isize).value();
                    let v = bytecode.length();
                    candidate.total_size = candidate.total_size.wrapping_add(v);
                    let v_2 = bytecode.length();
                    candidate.own_size = candidate.own_size.wrapping_add(v_2);
                    let mut inlined_bytecode_size: u32 = 0;
                    let function = *candidate.functions.p().cast::<OptionalJSFunctionRef>().offset(i as isize);
                    if function.to_bool() {
                        let code = Ptr::to(&mut function.arrow()).arrow().code(self.broker());
                        if code.to_bool() {
                            inlined_bytecode_size = Ptr::to(&mut code.arrow()).arrow().get_inlined_bytecode_size();
                            candidate.total_size = candidate.total_size.wrapping_add(inlined_bytecode_size as i32);
                        }
                    }
                    let mut this_function_small = false;
                    if is_small(bytecode.length().wrapping_add(inlined_bytecode_size as i32)) {
                        this_function_small = true;
                    } else if candidate.has_heapnumber_params && is_small_with_heap_number_param(bytecode.length()) {
                        this_function_small = true;
                    }
                    candidate_is_small = candidate_is_small && this_function_small;
                }
            }
            i += 1;
        }
        if !can_inline_candidate && candidate.num_functions == 1 {
            return Reducer::no_change();
        }
        // Gather feedback on how often this call site has been hit before.
        if matches!(node.opcode(), IrOpcodeValue::JSCall) {
            let p = *call_parameters_of(node.op());
            candidate.frequency = *p.frequency();
        } else {
            let p = *construct_parameters_of(node.op());
            candidate.frequency = *p.frequency();
        }
        // Don't consider a {candidate} whose frequency is below the
        // threshold, i.e. a call site that is only hit once every N
        // invocations of the caller.
        if candidate.frequency.is_known()
            && (candidate.frequency.value() as f64) < V8_FLAGS.min_inlining_frequency.to_value()
        {
            return Reducer::no_change();
        }
        // A copy of a function inside of itself also makes the function run less
        // often, so the first copy saves half of the calls, and the next one a third
        // of what is left.
        if copies > 0 && candidate.frequency.is_known() {
            candidate.frequency =
                CallFrequency::with_value(candidate.frequency.value() / 1i32.wrapping_add(copies) as f32);
        }
        // Found a candidate. Insert it into the set of seen nodes s.t. we don't
        // revisit in the future. Note this insertion happens here and not earlier in
        // order to make inlining decisions order-independent. A node may not be a
        // candidate when first seen, but later reductions may turn it into a valid
        // candidate. In that case, the node should be revisited by
        // JSInliningHeuristic.
        SetU32ZoneAllocator::insert(&self.seen, Ptr::to(&mut node.id()));
        if !can_inline_candidate {
            return self.dispatch_candidate(candidate.p());
        }
        // Forcibly inline small functions here. In the case of polymorphic inlining
        // candidate_is_small is set only when all functions are small.
        if candidate_is_small && self.total_ignored_bytecode_size < self.max_inlined_bytecode_size_small_total {
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl_4(
                    shl::<_, 2>(
                        shl_2(
                            shl::<_, 42>(t, Ptr::new(rt::literal(b"Inlining small function(s) at call site #\0"))),
                            node.id(),
                        ),
                        Ptr::new(rt::literal(b":\0")),
                    ),
                    node.op().mnemonic(),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return self.inline_candidate(candidate.p(), InlineMode::SmallFunction);
        }
        if self.total_inlined_bytecode_size >= self.max_inlined_bytecode_size_absolute {
            return if candidate.num_functions > 1 {
                self.dispatch_candidate(candidate.p())
            } else {
                Reducer::no_change()
            };
        }
        // In the general case we remember the candidate for later.
        SetJSInliningHeuristicCandidate::insert_copy_3(&self.candidates, candidate.p());
        Reducer::no_change()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn max_inlined_bytecode_size_cumulative() -> i32 {
        // With a single worker thread there are at most two processors. Then the
        // program itself has to wait for some of the compilation, so less is inlined.
        let size = V8_FLAGS.max_inlined_bytecode_size_cumulative.to_value();
        if V8::get_current_platform().number_of_worker_threads() > 1 { size } else { size / 3 }
    }

    /// Processes the list of candidates gathered while the reducer was running,
    /// and inlines call sites that the heuristic determines to be important.
    pub unsafe fn finalize(&self) {
        if SetJSInliningHeuristicCandidate::empty(&self.candidates) {
            // Nothing to do without candidates.
            return;
        }
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            self.print_candidates();
        }
        // We inline at most one candidate in every iteration of the fixpoint.
        // This is to ensure that we don't consume the full inlining budget
        // on things that aren't called very often.
        // TODO(bmeurer): Use std::priority_queue instead of std::set here.
        while !SetJSInliningHeuristicCandidate::empty(&self.candidates) {
            let i = SetJSInliningHeuristicCandidate::begin_mut(&self.candidates);
            let candidate = *i.deref();
            SetJSInliningHeuristicCandidate::erase(&self.candidates, i);
            // Ignore this candidate if it's no longer valid.
            if !IrOpcode::is_inlinee_opcode(candidate.node.opcode()) {
                continue;
            }
            if candidate.node.is_dead() {
                continue;
            }
            // We re-check has_heap_number_input_or_output because the inputs/outputs of this
            // function could have previously been function calls that now have been
            // inlined and thusly revealed HeapNumbers.
            if has_heap_number_input_or_output(candidate.node)
                && is_small_with_heap_number_param(candidate.own_size)
                && self.total_ignored_bytecode_size < self.max_inlined_bytecode_size_small_total
            {
                let reduction = self.inline_candidate(candidate.p(), InlineMode::SmallFunction);
                if reduction.changed() {
                    return;
                }
            }
            // The larger a function is, the more often it has to be called.
            if candidate.frequency.is_known()
                && (candidate.frequency.value() as f64)
                    < V8_FLAGS.min_inlining_frequency_per_byte.to_value() * candidate.total_size as f64
            {
                if candidate.num_functions > 1 {
                    let reduction = self.dispatch_candidate(candidate.p());
                    if reduction.changed() {
                        return;
                    }
                }
                continue;
            }
            // Make sure we have some extra budget left, so that any small functions
            // exposed by this function would be given a chance to inline.
            let size_of_candidate =
                candidate.total_size as f64 * V8_FLAGS.reserve_inline_budget_scale_factor.to_value();
            let total_size = self.total_inlined_bytecode_size.wrapping_add(rt::f64_to_i32(size_of_candidate));
            if total_size > self.max_inlined_bytecode_size_cumulative {
                self.info.set_could_not_inline_all_candidates();
                if candidate.num_functions > 1 {
                    // Some of the targets may still fit in.
                    let reduction = self.dispatch_candidate(candidate.p());
                    if reduction.changed() {
                        return;
                    }
                }
                // Try if any smaller functions are available to inline.
                continue;
            }
            let reduction = self.inline_candidate(candidate.p(), InlineMode::Normal);
            if reduction.changed() {
                return;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAndIndex {
    pub node: Ptr<Node>,
    pub index: i32,
}

pub unsafe fn collect_state_values_owned_uses(
    node: Ptr<Node>,
    state_values: Ptr<Node>,
    uses_buffer: Ptr<NodeAndIndex>,
    use_count: Ptr<usize>,
    max_uses: usize,
) -> bool {
    if matches!(state_values.opcode(), IrOpcodeValue::DeadValue) {
        return false;
    }
    // Only accumulate states that are not shared with other users.
    if state_values.use_count() > 1 {
        return true;
    }
    let mut i: i32 = 0;
    while i < state_values.input_count() {
        let input = state_values.input_at(i);
        if matches!(input.opcode(), IrOpcodeValue::StateValues) {
            if !collect_state_values_owned_uses(node, input, uses_buffer, use_count, max_uses) {
                return false;
            }
        } else if input == node {
            if *use_count >= max_uses {
                return false;
            }
            *uses_buffer.add(*use_count).m() = NodeAndIndex { node: state_values, index: i };
            *use_count.m() = (*use_count).wrapping_add(1);
        }
        i += 1;
    }
    true
}

impl JSInliningHeuristic {
    pub unsafe fn duplicate_state_values_and_rename(
        &self,
        state_values: Ptr<Node>,
        from: Ptr<Node>,
        to: Ptr<Node>,
        mode: StateCloneMode,
    ) -> Ptr<Node> {
        // Only rename in states that are not shared with other users. This needs to
        // be in sync with the condition in {collect_state_values_owned_uses}.
        rt::dcheck!(!matches!(state_values.opcode(), IrOpcodeValue::DeadValue));
        let mut copy: Ptr<Node> = if matches!(mode, StateCloneMode::ChangeInPlace) && state_values.use_count() <= 1 {
            state_values
        } else {
            Ptr::null()
        };
        let mut i: i32 = 0;
        while i < state_values.input_count() {
            let input = state_values.input_at(i);
            let processed: Ptr<Node> = if matches!(input.opcode(), IrOpcodeValue::StateValues) {
                self.duplicate_state_values_and_rename(input, from, to, mode)
            } else if input == from {
                to
            } else {
                input
            };
            if processed != input {
                if copy.is_null() {
                    copy = self.graph().clone_node(state_values);
                }
                copy.replace_input(i, processed);
            }
            i += 1;
        }
        if !copy.is_null() { copy } else { state_values }
    }
}

pub unsafe fn collect_frame_state_unique_uses(
    node: Ptr<Node>,
    frame_state: FrameState,
    uses_buffer: Ptr<NodeAndIndex>,
    use_count: Ptr<usize>,
    max_uses: usize,
) -> bool {
    // Only accumulate states that are not shared with other users.
    if frame_state.base.base.use_count() > 1 {
        return true;
    }
    if frame_state.stack() == node {
        if *use_count >= max_uses {
            return false;
        }
        *uses_buffer.add(*use_count).m() =
            NodeAndIndex { node: frame_state.to_node_ptr(), index: FrameState::FRAME_STATE_STACK_INPUT };
        *use_count.m() = (*use_count).wrapping_add(1);
    }
    if !collect_state_values_owned_uses(node, frame_state.locals(), uses_buffer, use_count, max_uses) {
        return false;
    }
    true
}

impl JSInliningHeuristic {
    pub unsafe fn duplicate_frame_state_and_rename(
        &self,
        frame_state: FrameState,
        from: Ptr<Node>,
        to: Ptr<Node>,
        mode: StateCloneMode,
    ) -> FrameState {
        // Only rename in states that are not shared with other users. This needs to
        // be in sync with the condition in {duplicate_frame_state_and_rename}.
        if frame_state.base.base.use_count() > 1 {
            return frame_state;
        }
        let mut copy: Ptr<Node> =
            if matches!(mode, StateCloneMode::ChangeInPlace) { frame_state.to_node_ptr() } else { Ptr::null() };
        if frame_state.stack() == from {
            if copy.is_null() {
                copy = self.graph().clone_node(frame_state.to_node_ptr());
            }
            copy.replace_input(FrameState::FRAME_STATE_STACK_INPUT, to);
        }
        let locals = frame_state.locals();
        let new_locals = self.duplicate_state_values_and_rename(locals, from, to, mode);
        if new_locals != locals {
            if copy.is_null() {
                copy = self.graph().clone_node(frame_state.to_node_ptr());
            }
            copy.replace_input(FrameState::FRAME_STATE_LOCALS_INPUT, new_locals);
        }
        if !copy.is_null() { FrameState::new(copy) } else { frame_state }
    }

    /// The operator of {node} for one of {num_calls} calls that replace it.
    pub unsafe fn split_call_operator(&self, node: Ptr<Node>, num_calls: i32) -> Ptr<Operator> {
        // There is no feedback on how often each target is called.
        let split = move |frequency: CallFrequency| {
            if frequency.is_known() {
                CallFrequency::with_value(frequency.value() / num_calls as f32)
            } else {
                frequency
            }
        };
        if matches!(node.opcode(), IrOpcodeValue::JSCall) {
            let p = call_parameters_of(node.op());
            return self.jsgraph().javascript().call(
                p.arity(),
                Ptr::to(&mut split(*p.frequency())),
                p.feedback(),
                p.convert_mode(),
                p.speculation_mode(),
                p.feedback_relation(),
            );
        }
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSConstruct));
        let p = construct_parameters_of(node.op());
        self.jsgraph().javascript().construct_u32(p.arity(), Ptr::to(&mut split(*p.frequency())), p.feedback())
    }

    pub unsafe fn try_reuse_dispatch(
        &self,
        node: Ptr<Node>,
        callee: Ptr<Node>,
        if_successes: Ptr<Ptr<Node>>,
        calls: Ptr<Ptr<Node>>,
        inputs: Ptr<Ptr<Node>>,
        input_count: i32,
        num_calls: Ptr<i32>,
    ) -> bool {
        // We will try to reuse the control flow branch created for computing
        // the {callee} target of the call. We only reuse the branch if there
        // is no side-effect between the call and the branch, and if the callee is
        // only used as the target (and possibly also in the related frame states).

        // We are trying to match the following pattern:
        //
        //         C1     C2
        //          .     .
        //          |     |
        //         Merge(merge)  <-----------------+
        //           ^    ^                        |
        //  V1  V2   |    |         E1  E2         |
        //   .  .    |    +----+     .  .          |
        //   |  |    |         |     |  |          |
        //  Phi(callee)      effect_phi(effect_phi) |
        //     ^                    ^              |
        //     |                    |              |
        //     +----+               |              |
        //     |    |               |              |
        //     |   state_values      |              |
        //     |       ^            |              |
        //     +----+  |            |              |
        //     |    |  |            |              |
        //     |    FrameState      |              |
        //     |           ^        |              |
        //     |           |        |          +---+
        //     |           |        |          |   |
        //     +----+     checkpoint(checkpoint)   |
        //     |    |           ^                  |
        //     |    state_values |    +-------------+
        //     |        |       |    |
        //     +-----+  |       |    |
        //     |     |  |       |    |
        //     |     FrameState |    |
        //     |             ^  |    |
        //     +-----------+ |  |    |
        //                  Call(node)
        //                   |
        //                   |
        //                   .
        //
        // The {callee} here is a phi that merges the possible call targets, {node}
        // is the actual call that we will try to duplicate and connect to the
        // control that comes into {merge}. There can be a {checkpoint} between
        // the call and the calle phi.
        //
        // The idea is to get rid of the merge, effect phi and phi, then duplicate
        // the call (with all the frame states and such), and connect the duplicated
        // calls and states directly to the inputs of the ex-phi, ex-effect-phi and
        // ex-merge. The tricky part is to make sure that there is no interference
        // from the outside. In particular, there should not be any unaccounted uses
        // of the  phi, effect-phi and merge because we will remove them from
        // the graph.
        //
        //     V1              E1   C1  V2   E2               C2
        //     .                .    .  .    .                .
        //     |                |    |  |    |                |
        //     +----+           |    |  +----+                |
        //     |    |           |    |  |    |                |
        //     |   state_values  |    |  |   state_values       |
        //     |       ^        |    |  |       ^             |
        //     +----+  |        |    |  +----+  |             |
        //     |    |  |        |    |  |    |  |             |
        //     |    FrameState  |    |  |    FrameState       |
        //     |           ^    |    |  |           ^         |
        //     |           |    |    |  |           |         |
        //     |           |    |    |  |           |         |
        //     +----+     Checkpoint |  +----+     Checkpoint |
        //     |    |           ^    |  |    |           ^    |
        //     |    state_values |    |  |    state_values |    |
        //     |        |       |    |  |        |       |    |
        //     +-----+  |       |    |  +-----+  |       |    |
        //     |     |  |       |    |  |     |  |       |    |
        //     |     FrameState |    |  |     FrameState |    |
        //     |              ^ |    |  |              ^ |    |
        //     +-------------+| |    |  +-------------+| |    |
        //                   Call----+                Call----+
        //                     |                       |
        //                     +-------+  +------------+
        //                             |  |
        //                             Merge
        //                             effect_phi
        //                             Phi
        //                              |
        //                             ...

        // Bailout if the call is not polymorphic anymore (other reducers might
        // have replaced the callee phi with a constant).
        if !matches!(callee.opcode(), IrOpcodeValue::Phi) {
            return false;
        }
        // If there is a control node between the callee computation
        // and the call, bail out.
        let merge = NodeProperties::get_control_input(callee, 0);
        if NodeProperties::get_control_input(node, 0) != merge {
            return false;
        }
        // If there is a non-checkpoint effect node between the callee computation
        // and the call, bail out. We will drop any checkpoint between the call and
        // the callee phi because the callee computation should have its own
        // checkpoint that the call can fall back to.
        let mut checkpoint: Ptr<Node> = Ptr::null();
        let mut effect = NodeProperties::get_effect_input(node, 0);
        if matches!(effect.opcode(), IrOpcodeValue::Checkpoint) {
            checkpoint = effect;
            if NodeProperties::get_control_input(checkpoint, 0) != merge {
                return false;
            }
            effect = NodeProperties::get_effect_input(effect, 0);
        }
        if !matches!(effect.opcode(), IrOpcodeValue::EffectPhi) {
            return false;
        }
        if NodeProperties::get_control_input(effect, 0) != merge {
            return false;
        }
        let effect_phi = effect;
        // The effect phi, the callee, the call and the checkpoint must be the only
        // users of the merge.
        let range = merge.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let merge_use = begin.deref();
            if merge_use != effect_phi && merge_use != callee && merge_use != node && merge_use != checkpoint {
                return false;
            }
            begin.inc();
        }
        // The effect phi must be only used by the checkpoint or the call.
        let range_2 = effect_phi.uses();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let effect_phi_use = begin_2.deref();
            if effect_phi_use != node && effect_phi_use != checkpoint {
                return false;
            }
            begin_2.inc();
        }
        // We must replace the callee phi with the appropriate constant in
        // the entire subgraph reachable by inputs from the call (terminating
        // at phis and merges). Since we do not want to walk (and later duplicate)
        // the subgraph here, we limit the possible uses to this set:
        //
        // 1. In the call (as a target).
        // 2. The checkpoint between the call and the callee computation merge.
        // 3. The lazy deoptimization frame state.
        //
        // This corresponds to the most common pattern, where the function is
        // called with only local variables or constants as arguments.
        //
        // To check the uses, we first collect all the occurrences of callee in 1, 2
        // and 3, and then we check that all uses of callee are in the collected
        // occurrences. If there is an unaccounted use, we do not try to rewire
        // the control flow.
        //
        // Note: With CFG, this would be much easier and more robust - we would just
        // duplicate all the nodes between the merge and the call, replacing all
        // occurrences of the {callee} phi with the appropriate constant.

        // First compute the set of uses that are only reachable from 2 and 3.
        let max_uses: usize = 8;
        rt::local!(replaceable_uses, [NodeAndIndex; 8]);
        let mut replaceable_uses_count: usize = 0;
        // Collect the uses to check case 2.
        let mut checkpoint_state: Ptr<Node> = Ptr::null();
        if !checkpoint.is_null() {
            checkpoint_state = NodeProperties::get_frame_state_input(checkpoint);
            // {checkpoint} may still be on the GraphReducer stack while its FrameState
            // input has already been replaced with DeadValue by DeadCodeElimination.
            if !matches!(checkpoint_state.opcode(), IrOpcodeValue::FrameState) {
                return false;
            }
            if !collect_frame_state_unique_uses(
                callee,
                FrameState::new(checkpoint_state),
                replaceable_uses.cast(),
                replaceable_uses_count.p(),
                max_uses,
            ) {
                return false;
            }
        }
        // Collect the uses to check case 3.
        let frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        if !collect_frame_state_unique_uses(
            callee,
            frame_state,
            replaceable_uses.cast(),
            replaceable_uses_count.p(),
            max_uses,
        ) {
            return false;
        }
        // Bail out if there is a use of {callee} that is not reachable from 1, 2
        // and 3.
        let range_3 = callee.use_edges();
        let begin_3 = range_3.begin();
        let end_3 = range_3.end();
        while begin_3.ne(end_3) {
            'next: {
                let edge = begin_3.deref();
                // Case 1 (use by the call as a target).
                if edge.from() == node && edge.index() == 0 {
                    break 'next;
                }
                // Case 2 and 3 - used in checkpoint and/or lazy deopt frame states.
                let mut found = false;
                for i in 0..replaceable_uses_count {
                    if replaceable_uses.cast::<NodeAndIndex>().add(i).node == edge.from()
                        && replaceable_uses.cast::<NodeAndIndex>().add(i).index == edge.index()
                    {
                        found = true;
                        break;
                    }
                }
                if !found {
                    return false;
                }
            }
            begin_3.inc();
        }
        *num_calls.m() = callee.op().value_input_count();
        let call_op = self.split_call_operator(node, *num_calls);
        // Clone the call and the framestate, including the uniquely reachable
        // state values, making sure that we replace the phi with the constant.
        let mut i: i32 = 0;
        while i < *num_calls {
            // Clone the calls for each branch.
            // We need to specialize the calls to the correct target, effect, and
            // control. We also need to duplicate the checkpoint and the lazy
            // frame state, and change all the uses of the callee to the constant
            // callee.
            let target = callee.input_at(i);
            let mut effect_phi_effect = effect_phi.input_at(i);
            let control = merge.input_at(i);
            if !checkpoint.is_null() {
                // Duplicate the checkpoint.
                let new_checkpoint_state = self.duplicate_frame_state_and_rename(
                    FrameState::new(checkpoint_state),
                    callee,
                    target,
                    if i == (*num_calls).wrapping_sub(1) {
                        StateCloneMode::ChangeInPlace
                    } else {
                        StateCloneMode::CloneState
                    },
                );
                effect_phi_effect = self.graph().new_node_node_node_operator_2(
                    checkpoint.op(),
                    new_checkpoint_state,
                    effect_phi_effect,
                    control,
                );
            }
            // Duplicate the call.
            let new_lazy_frame_state = self.duplicate_frame_state_and_rename(
                frame_state,
                callee,
                target,
                if i == (*num_calls).wrapping_sub(1) {
                    StateCloneMode::ChangeInPlace
                } else {
                    StateCloneMode::CloneState
                },
            );
            *inputs.add(0).m() = target;
            *inputs.offset(input_count.wrapping_sub(3) as isize).m() = new_lazy_frame_state.to_node_ptr();
            *inputs.offset(input_count.wrapping_sub(2) as isize).m() = effect_phi_effect;
            *inputs.offset(input_count.wrapping_sub(1) as isize).m() = control;
            let p = if_successes.offset(i as isize);
            *p.m() = self.graph().new_node_with_input_count(call_op, input_count, inputs, false);
            *calls.offset(i as isize).m() = *p;
            i += 1;
        }
        // Mark the control inputs dead, so that we can kill the merge.
        node.replace_input(input_count.wrapping_sub(1), self.jsgraph().dead());
        callee.replace_input(*num_calls, self.jsgraph().dead());
        effect_phi.replace_input(*num_calls, self.jsgraph().dead());
        if !checkpoint.is_null() {
            checkpoint.replace_input(2, self.jsgraph().dead());
        }
        merge.kill();
        true
    }

    pub unsafe fn create_or_reuse_dispatch(
        &self,
        node: Ptr<Node>,
        callee: Ptr<Node>,
        candidate: Ptr<JSInliningHeuristicCandidate>,
        if_successes: Ptr<Ptr<Node>>,
        calls: Ptr<Ptr<Node>>,
        inputs: Ptr<Ptr<Node>>,
        input_count: i32,
        num_calls: Ptr<i32>,
    ) {
        let _position = rt::scoped(SourcePositionTableScope::new(
            self.source_positions,
            self.source_positions.get_source_position(node),
        ));
        if self.try_reuse_dispatch(node, callee, if_successes, calls, inputs, input_count, num_calls) {
            return;
        }
        let mut fallthrough_control = NodeProperties::get_control_input(node, 0);
        *num_calls.m() = candidate.num_functions;
        let call_op = self.split_call_operator(node, *num_calls);
        // Create the appropriate control flow to dispatch to the cloned calls.
        let mut i: i32 = 0;
        while i < *num_calls {
            // TODO(2206): Make comparison be based on underlying SharedFunctionInfo
            // instead of the target JSFunction reference directly.
            let target = self.jsgraph().constant_no_hole_object_ref(
                candidate.functions.p().cast::<OptionalJSFunctionRef>().offset(i as isize).value().base.base.base.base,
                self.broker(),
            );
            if i != (*num_calls).wrapping_sub(1) {
                let check = self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), callee, target);
                let branch = self.graph().new_node_with_2_nodes(
                    self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                    check,
                    fallthrough_control,
                );
                fallthrough_control = self.graph().new_node_with_node(self.common().if_false(), branch);
                *if_successes.offset(i as isize).m() = self.graph().new_node_with_node(self.common().if_true(), branch);
            } else {
                *if_successes.offset(i as isize).m() = fallthrough_control;
            }
            // Clone the calls for each branch.
            // The first input to the call is the actual target (which we specialize
            // to the known {target}); the last input is the control dependency.
            // We also specialize the new.target of JSConstruct {node}s if it refers
            // to the same node as the {node}'s target input, so that we can later
            // properly inline the JSCreate operations.
            if matches!(node.opcode(), IrOpcodeValue::JSConstruct) {
                // TODO(jgruber, v8:10675): This branch seems unreachable.
                if *inputs.offset(JSConstructNode::target_index() as isize)
                    == *inputs.offset(JSConstructNode::new_target_index() as isize)
                {
                    *inputs.offset(JSConstructNode::new_target_index() as isize).m() = target;
                }
            }
            *inputs.offset(JSCallOrConstructNode::target_index() as isize).m() = target;
            *inputs.offset(input_count.wrapping_sub(1) as isize).m() = *if_successes.offset(i as isize);
            let p = if_successes.offset(i as isize);
            *p.m() = self.graph().new_node_with_input_count(call_op, input_count, inputs, false);
            *calls.offset(i as isize).m() = *p;
            i += 1;
        }
    }

    /// Replaces a polymorphic call by a dispatch to one call for each of the known
    /// targets, without inlining them now. Calls of a known target are cheaper than
    /// calls of any function, and they become candidates of their own.
    pub unsafe fn dispatch_candidate(&self, candidate: Ptr<JSInliningHeuristicCandidate>) -> Reduction {
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_4(
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 44>(t, Ptr::new(rt::literal(b"Dispatching to known targets at call site #\0"))),
                        candidate.node.id(),
                    ),
                    Ptr::new(rt::literal(b":\0")),
                ),
                candidate.node.op().mnemonic(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        self.inline_candidate(candidate, InlineMode::DispatchOnly)
    }

    pub unsafe fn inline_candidate(&self, candidate: Ptr<JSInliningHeuristicCandidate>, mode: InlineMode) -> Reduction {
        let small_function = matches!(mode, InlineMode::SmallFunction);
        let mut num_calls = candidate.num_functions;
        let node = candidate.node;
        rt::dcheck!(!matches!(node.opcode(), IrOpcodeValue::JSWasmCall));
        if num_calls == 1 {
            rt::dcheck!(!matches!(mode, InlineMode::DispatchOnly));
            let reduction = self.inliner.reduce_js_call(node);
            if reduction.changed() {
                if small_function {
                    let v = candidate.bytecode[0].value().length();
                    self.m().total_ignored_bytecode_size = self.total_ignored_bytecode_size.wrapping_add(v);
                } else {
                    let v = candidate.bytecode[0].value().length();
                    self.m().total_inlined_bytecode_size = self.total_inlined_bytecode_size.wrapping_add(v);
                }
            }
            return reduction;
        }
        // Expand the JSCall/JSConstruct node to a subgraph first if
        // we have multiple known target functions.
        rt::dcheck!(1 < num_calls);
        rt::local!(calls, [Ptr<Node>; (Self::MAX_CALL_POLYMORPHISM + 1) as usize]);
        let mut if_successes = rt::room!([Ptr<Node>; Self::MAX_CALL_POLYMORPHISM as usize]);
        let callee = NodeProperties::get_value_input(node, 0);
        // Re-collect functions from the live node to check for mutations. This
        // should be rare, but can still happen if the callee has been mutated
        // in-place following another inlining.
        let mut current_candidate = self.collect_functions(node, Self::MAX_CALL_POLYMORPHISM);
        if current_candidate.num_functions != candidate.num_functions {
            // Transitioned from Phi to non-phi or vice versa, or a phi changed input
            // count.
            // TODO(dmercadier): transitioning from Phi to non-phi is actually
            // something for which we should probably still inline.. Maybe we could
            // re-queue the candidate or something like that.
            return Reducer::no_change();
        }
        for i in 0..candidate.num_functions {
            if !heap_refs::eq(
                *current_candidate.functions.p().cast::<OptionalJSFunctionRef>().offset(i as isize),
                *candidate.functions.p().cast::<OptionalJSFunctionRef>().offset(i as isize),
            ) {
                // A phi input changed.
                return Reducer::no_change();
            }
        }
        // Setup the inputs for the cloned call nodes.
        let input_count = node.input_count();
        let inputs = self.graph().zone().allocate_array::<Ptr<Node>>(input_count as usize);
        for i in 0..input_count {
            *inputs.offset(i as isize).m() = node.input_at(i);
        }
        // Create the appropriate control flow to dispatch to the cloned calls.
        self.create_or_reuse_dispatch(
            node,
            callee,
            candidate,
            if_successes.p().cast(),
            calls.cast(),
            inputs,
            input_count,
            num_calls.p(),
        );
        // Check if we have an exception projection for the call {node}.
        let mut if_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(node, if_exception.p()) {
            rt::local!(if_exceptions, [Ptr<Node>; (Self::MAX_CALL_POLYMORPHISM + 1) as usize]);
            let mut i: i32 = 0;
            while i < num_calls {
                *if_successes.p().cast::<Ptr<Node>>().offset(i as isize).m() = self
                    .graph()
                    .new_node_with_node(self.common().if_success(), *calls.cast::<Ptr<Node>>().offset(i as isize));
                *if_exceptions.cast::<Ptr<Node>>().offset(i as isize).m() = self.graph().new_node_with_2_nodes(
                    self.common().if_exception(),
                    *calls.cast::<Ptr<Node>>().offset(i as isize),
                    *calls.cast::<Ptr<Node>>().offset(i as isize),
                );
                i += 1;
            }
            // Morph the {if_exception} projection into a join.
            let exception_control = self.graph().new_node_with_input_count(
                self.common().merge(num_calls),
                num_calls,
                if_exceptions.cast(),
                false,
            );
            *if_exceptions.cast::<Ptr<Node>>().offset(num_calls as isize).m() = exception_control;
            let exception_effect = self.graph().new_node_with_input_count(
                self.common().effect_phi(num_calls),
                num_calls.wrapping_add(1),
                if_exceptions.cast(),
                false,
            );
            let exception_value = self.graph().new_node_with_input_count(
                self.common().phi(MachineRepresentation::Tagged, num_calls),
                num_calls.wrapping_add(1),
                if_exceptions.cast(),
                false,
            );
            self.replace_with_value(if_exception, exception_value, exception_effect, exception_control);
        }
        // Morph the original call site into a join of the dispatched call sites.
        let control = self.graph().new_node_with_input_count(
            self.common().merge(num_calls),
            num_calls,
            if_successes.p().cast(),
            false,
        );
        *calls.cast::<Ptr<Node>>().offset(num_calls as isize).m() = control;
        let effect = self.graph().new_node_with_input_count(
            self.common().effect_phi(num_calls),
            num_calls.wrapping_add(1),
            calls.cast(),
            false,
        );
        let value = self.graph().new_node_with_input_count(
            self.common().phi(MachineRepresentation::Tagged, num_calls),
            num_calls.wrapping_add(1),
            calls.cast(),
            false,
        );
        self.replace_with_value(node, value, effect, control);
        // The cloned call sites are visited later, each with its known target.
        if matches!(mode, InlineMode::DispatchOnly) {
            return AdvancedReducer::replace(value);
        }
        // Inline the individual, cloned call sites.
        let mut i: i32 = 0;
        while i < num_calls && self.total_inlined_bytecode_size < self.max_inlined_bytecode_size_absolute {
            if *candidate.can_inline_function.p().cast::<bool>().offset(i as isize)
                && (small_function || self.total_inlined_bytecode_size < self.max_inlined_bytecode_size_cumulative)
            {
                let call = *calls.cast::<Ptr<Node>>().offset(i as isize);
                let reduction = self.inliner.reduce_js_call(call);
                if reduction.changed() {
                    if small_function {
                        let v = candidate
                            .bytecode
                            .p()
                            .cast::<OptionalBytecodeArrayRef>()
                            .offset(i as isize)
                            .value()
                            .length();
                        self.m().total_ignored_bytecode_size = self.total_ignored_bytecode_size.wrapping_add(v);
                    } else {
                        let v = Ptr::to(
                            &mut candidate.bytecode.p().cast::<OptionalBytecodeArrayRef>().offset(i as isize).arrow(),
                        )
                        .arrow()
                        .length();
                        self.m().total_inlined_bytecode_size = self.total_inlined_bytecode_size.wrapping_add(v);
                    }
                    // Killing the call node is not strictly necessary, but it is safer to
                    // make sure we do not resurrect the node.
                    call.kill();
                }
            }
            i += 1;
        }
        AdvancedReducer::replace(value)
    }
}

impl CandidateCompare {
    pub unsafe fn call(
        &self,
        left: Ptr<JSInliningHeuristicCandidate>,
        right: Ptr<JSInliningHeuristicCandidate>,
    ) -> bool {
        let inline_left_first = true;
        let inline_right_first = false;
        if right.frequency.is_unknown() {
            if left.frequency.is_unknown() {
                // If left and right are both unknown then the ordering is indeterminate,
                // which breaks strict weak ordering requirements, so we fall back to the
                // node id as a tie breaker.
                if left.total_size < right.total_size {
                    return inline_left_first;
                } else if left.total_size > right.total_size {
                    return inline_right_first;
                } else {
                    return left.node.id() > right.node.id();
                }
            } else {
                return inline_left_first;
            }
        } else if left.frequency.is_unknown() {
            return inline_right_first;
        }
        let left_score = left.frequency.value() / left.total_size as f32;
        let right_score = right.frequency.value() / right.total_size as f32;
        if left_score > right_score {
            inline_left_first
        } else if left_score < right_score {
            inline_right_first
        } else {
            left.node.id() > right.node.id()
        }
    }
}

impl JSInliningHeuristic {
    /// Dumps candidates to console.
    pub unsafe fn print_candidates(&self) {
        rt::object!(os = StdoutStream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(os.cast(), c"Budget used: ".p()).shl_i32(self.total_inlined_bytecode_size),
                    c"/".p(),
                )
                .shl_i32(self.max_inlined_bytecode_size_cumulative),
                c" -- ".p(),
            )
            .shl_usize(SetJSInliningHeuristicCandidate::size(&self.candidates)),
            c" candidate(s) for inlining:".p(),
        )
        .shl(Some(endl_plain));
        let begin = SetJSInliningHeuristicCandidate::begin_mut(&self.candidates);
        let end = SetJSInliningHeuristicCandidate::end_mut(&self.candidates);
        while ne_tree_const_iterator(begin, end) {
            let candidate = begin.deref();
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_call_frequency(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(os.cast(), c"- candidate: ".p()),
                                            candidate.node.op().mnemonic(),
                                        ),
                                        c" node #".p(),
                                    )
                                    .shl_u32(candidate.node.id()),
                                    c" with frequency ".p(),
                                ),
                                candidate.frequency.p(),
                            ),
                            c", has_heapnum_param:".p(),
                        )
                        .shl_bool(candidate.has_heapnumber_params),
                        Ptr::new(rt::EMPTY.as_ptr()),
                    ),
                    c", ".p(),
                )
                .shl_i32(candidate.num_functions),
                c" target(s):".p(),
            )
            .shl(Some(endl_plain));
            let mut i: i32 = 0;
            while i < candidate.num_functions {
                let shared: SharedFunctionInfoRef =
                    if candidate.functions.p().cast::<OptionalJSFunctionRef>().offset(i as isize).has_value() {
                        Ptr::to(&mut candidate.functions.p().cast::<OptionalJSFunctionRef>().offset(i as isize).arrow())
                            .arrow()
                            .shared(self.broker())
                    } else {
                        candidate.shared_info.value()
                    };
                print_object_ref(print_str(os.cast(), c"  - target: ".p()), shared.base.base);
                if candidate.bytecode.p().cast::<OptionalBytecodeArrayRef>().offset(i as isize).has_value() {
                    print_str(os.cast(), c", bytecode size: ".p()).shl_i32(
                        Ptr::to(
                            &mut candidate.bytecode.p().cast::<OptionalBytecodeArrayRef>().offset(i as isize).arrow(),
                        )
                        .arrow()
                        .length(),
                    );
                    let function = *candidate.functions.p().cast::<OptionalJSFunctionRef>().offset(i as isize);
                    if function.to_bool() {
                        let code = Ptr::to(&mut function.arrow()).arrow().code(self.broker());
                        if code.to_bool() {
                            let inlined_bytecode_size = Ptr::to(&mut code.arrow()).arrow().get_inlined_bytecode_size();
                            if inlined_bytecode_size > 0 {
                                print_str(os.cast(), c", existing opt code's inlined bytecode size: ".p())
                                    .shl_u32(inlined_bytecode_size);
                            }
                        }
                    }
                } else {
                    print_str(os.cast(), c", no bytecode".p());
                }
                os.cast::<ostream>().shl(Some(endl_plain));
                i += 1;
            }
            begin.inc();
        }
    }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn dependencies(&self) -> Ptr<CompilationDependencies> { self.broker().dependencies() }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/compiler/js_inlining_heuristic.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
