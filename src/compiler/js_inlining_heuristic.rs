// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-inlining-heuristic.cc, src/compiler/js-inlining-heuristic.h

use crate::lib::ostream::{basic_ostream, print_str, shl, shl_2, shl_3, shl_4};
use crate::lib::set::{SetJSInliningHeuristicCandidate, SetU32ZoneAllocator};
use crate::lib::string::CharTraitsI8;
use crate::lib::tree::{TreeConstIteratorJSInliningHeuristicCandidate, __tree_node, __tree_node_2, ne_tree_const_iterator};
use crate::src::base::logging::{check, check_implies};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::heap_refs;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, FrameState};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTableScope};
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, BytecodeArrayRef, CodeRef, FeedbackCellRef, FeedbackVectorRef, JSFunctionRef, ObjectRef,
    OptionalRef, SharedFunctionInfoRef, print_object_ref,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_inlining::JSInliner;
use crate::src::compiler::js_operator::{
    CallFrequency, CallParameters, ConstructParameters, JSCallOrConstructNode, JSConstructNodeBaseVtable,
    JSCreateClosureNode, call_parameters_of, construct_parameters_of, print_call_frequency,
};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Node, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_matchers::{HeapObjectMatcherImpl, ValueMatcherHeapObject};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{OpEqualToF64, OpHashF64, Operator, op_parameter};
use crate::src::compiler::simplified_operator::{SimplifiedOperatorBuilder, feedback_cell_of, field_access_of};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turboshaft::utils::{any_of, eq};
use crate::src::copies::lib::ostream::{endl, shl_feedback_cell_ref, shl_feedback_vector_ref, shl_shared_function_info_ref};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::numbers::conversions::is_smi_double;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoInlineability};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneSetJSInliningHeuristicCandidate, ZoneSetU32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliningHeuristic {
    pub base: AdvancedReducer,
    pub inliner: JSInliner,
    pub candidates: ZoneSetJSInliningHeuristicCandidate,
    pub seen: ZoneSetU32,
    pub source_positions: *mut SourcePositionTable,
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    pub info: *mut OptimizedCompilationInfo,
    pub total_inlined_bytecode_size: i32,
    pub total_ignored_bytecode_size: i32,
    pub mode: JSInliningHeuristicMode,
    pub max_inlined_bytecode_size_cumulative: i32,
    pub max_inlined_bytecode_size_absolute: i32,
    pub max_inlined_bytecode_size_small_total: i32,
}

impl JSInliningHeuristic {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneSetU32::destroy_2(&raw mut (*this).seen);
        ZoneSetJSInliningHeuristicCandidate::destroy(&raw mut (*this).candidates);
        JSInliner::destroy(&raw mut (*this).inliner);
        AdvancedReducer::destroy(this as *mut AdvancedReducer);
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
    pub functions: [OptionalRef<JSFunctionRef>; JSInliningHeuristic::MAX_CALL_POLYMORPHISM as usize],
    /// In the case of polymorphic inlining, this tells if each of the
    /// functions could be inlined.
    pub can_inline_function: [bool; JSInliningHeuristic::MAX_CALL_POLYMORPHISM as usize],
    /// Strong references to bytecode to ensure it is not flushed from SFI
    /// while choosing inlining candidates.
    pub bytecode: [OptionalRef<BytecodeArrayRef>; JSInliningHeuristic::MAX_CALL_POLYMORPHISM as usize],
    /// TODO(2206): For now polymorphic inlining is treated orthogonally to
    /// inlining based on SharedFunctionInfo. This should be unified and the
    /// above array should be switched to SharedFunctionInfo instead. Currently
    /// we use {num_functions == 1 && functions[0].is_null()} as an indicator.
    pub shared_info: OptionalRef<SharedFunctionInfoRef>,
    pub num_functions: i32,
    /// The call site at which to inline.
    pub node: *mut Node,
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

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StateCloneMode {
    CloneState,
    ChangeInPlace,
}

impl JSInliningHeuristic {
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
        mode: JSInliningHeuristicMode,
        wasm_native_module: *const NativeModule,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const JS_INLINING_HEURISTIC_VTABLE.0.0.slots as *const rt::Table;
        JSInliner::construct(
            &raw mut (*this).inliner,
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
        ZoneSetJSInliningHeuristicCandidate::construct(&raw mut (*this).candidates, local_zone);
        ZoneSetU32::construct(&raw mut (*this).seen, local_zone);
        (*this).source_positions = source_positions;
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
        (*this).info = info;
        (*this).total_inlined_bytecode_size = 0;
        (*this).total_ignored_bytecode_size = 0;
        (*this).mode = mode;
        (*this).max_inlined_bytecode_size_cumulative = (*V8_FLAGS.p()).max_inlined_bytecode_size_cumulative.to_i32();
        (*this).max_inlined_bytecode_size_absolute = (*V8_FLAGS.p()).max_inlined_bytecode_size_absolute.to_i32();
        (*this).max_inlined_bytecode_size_small_total = (*V8_FLAGS.p()).max_inlined_bytecode_size_small_total.to_i32();
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSInliningHeuristic".as_ptr() }

    #[inline]
    pub unsafe fn total_inlined_bytecode_size(this: *const Self) -> i32 {
        (*this).total_inlined_bytecode_size.wrapping_add((*this).total_ignored_bytecode_size)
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
                let mut v = rt::room!([OptionalRef<JSFunctionRef>; 4]);
                rt::construct_array(&raw mut v as *mut OptionalRef<JSFunctionRef>, rt::len(&raw const v), |e_2| {
                    *e_2 = OptionalRef::<JSFunctionRef>::new()
                });
                v
            },
            can_inline_function: [false; JSInliningHeuristic::MAX_CALL_POLYMORPHISM as usize],
            bytecode: {
                let mut v = rt::room!([OptionalRef<BytecodeArrayRef>; 4]);
                rt::construct_array(&raw mut v as *mut OptionalRef<BytecodeArrayRef>, rt::len(&raw const v), |e_4| {
                    *e_4 = OptionalRef::<BytecodeArrayRef>::new()
                });
                v
            },
            shared_info: OptionalRef::<SharedFunctionInfoRef>::new(),
            num_functions: 0,
            node: std::ptr::null_mut::<Node>(),
            frequency: CallFrequency::new(),
            total_size: 0,
            own_size: 0,
            has_heapnumber_params: false,
        }
    }
}

impl JSInliningHeuristic {
    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    /// TODO(neis): Make heap broker a component of JSGraph?
    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }

    #[inline]
    pub unsafe fn mode(this: *const Self) -> JSInliningHeuristicMode { (*this).mode }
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
    unsafe fn destroy(this: *mut JSInliningHeuristic) { JSInliningHeuristic::destroy(this) }
}

pub static JS_INLINING_HEURISTIC_VTABLE: rt::Const<(rt::VTable<JSInliningHeuristicVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSInliningHeuristicVtable {
            destroy: JSInliningHeuristic::destroy,
            delete: |p0| unsafe {
                JSInliningHeuristic::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: JSInliningHeuristic::reducer_name,
            finalize: JSInliningHeuristic::finalize,
            reduce: JSInliningHeuristic::reduce,
        },
    },));

pub unsafe fn is_small(size: i32) -> bool { size <= (*V8_FLAGS.p()).max_inlined_bytecode_size_small.to_i32() }

pub unsafe fn is_small_with_heap_number_param(size: i32) -> bool {
    size <= (*V8_FLAGS.p()).max_inlined_bytecode_size_small_with_heapnum_in_out.to_i32()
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

pub unsafe fn has_heap_number_input_or_output(node: *mut Node) -> bool {
    let input_count = Node::input_count(node);
    for j in 2..input_count {
        let input = Node::input_at(node, j);
        if matches!(Node::opcode(input), IrOpcodeValue::NumberConstant) {
            let value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(input));
            if !is_smi_double(value) {
                return true;
            }
        } else if matches!(Node::opcode(input), IrOpcodeValue::ChangeFloat64HoleToTagged) {
            return true;
        } else if matches!(Node::opcode(input), IrOpcodeValue::LoadField)
            && matches!(
                (*field_access_of(Node::op(input))).machine_type.representation(),
                MachineRepresentation::Float64
            )
        {
            return true;
        } else if has_number_inputs_and_outputs(Node::opcode(input)) {
            return true;
        }
    }
    let range = Node::use_edges(node);
    let mut begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let edge = begin.deref();
            if !NodeProperties::is_value_edge(edge) {
                break 'next;
            }
            if has_number_inputs_and_outputs(Node::opcode(edge.from())) {
                return true;
            }
        }
        UseEdgesIterator::inc(&raw mut begin);
    }
    false
}

pub unsafe fn can_consider_for_inlining(broker: *mut JSHeapBroker, feedback_cell: FeedbackCellRef) -> bool {
    let feedback_vector = FeedbackCellRef::feedback_vector(&raw const feedback_cell, broker);
    if !feedback_vector.has_value() {
        if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 35>(
                        shl_feedback_cell_ref(
                            shl::<StdoutStream, 17>(t.live(), rt::literal(b"Cannot consider \0")),
                            feedback_cell,
                        ),
                        rt::literal(b" for inlining (no feedback vector)\0"),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        return false;
    }
    let shared = FeedbackVectorRef::shared_function_info(
        ArrowOperatorHelper::<FeedbackVectorRef>::arrow(&mut feedback_vector.arrow()),
        broker,
    );
    if !SharedFunctionInfoRef::has_bytecode_array(&raw const shared) {
        if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 28>(
                        shl_shared_function_info_ref(
                            shl::<StdoutStream, 17>(t.live(), rt::literal(b"Cannot consider \0")),
                            shared,
                        ),
                        rt::literal(b" for inlining (no bytecode)\0"),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        return false;
    }
    // Ensure we have a persistent handle to the bytecode in order to avoid
    // flushing it during the remaining compilation.
    SharedFunctionInfoRef::get_bytecode_array(&raw const shared, broker);
    // Read feedback vector again in case it got flushed before we were able to
    // prevent flushing above.
    let feedback_vector_again = FeedbackCellRef::feedback_vector(&raw const feedback_cell, broker);
    if !feedback_vector_again.has_value() {
        if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 35>(
                        shl_shared_function_info_ref(
                            shl::<StdoutStream, 17>(t.live(), rt::literal(b"Cannot consider \0")),
                            shared,
                        ),
                        rt::literal(b" for inlining (no feedback vector)\0"),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        return false;
    }
    if !ObjectRef::equals(
        ArrowOperatorHelper::<FeedbackVectorRef>::arrow(&mut feedback_vector_again.arrow()) as *const ObjectRef,
        feedback_vector.deref().base.base,
    ) {
        // The new feedback vector likely contains lots of uninitialized slots, so
        // it doesn't make much sense to inline this function now.
        if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 40>(
                        shl_shared_function_info_ref(
                            shl::<StdoutStream, 17>(t.live(), rt::literal(b"Not considering \0")),
                            shared,
                        ),
                        rt::literal(b" for inlining (feedback vector changed)\0"),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        return false;
    }
    let inlineability = SharedFunctionInfoRef::get_inlineability(&raw const shared, CodeKind::TURBOFAN_JS, broker);
    if !matches!(inlineability, SharedFunctionInfoInlineability::IsInlineable) {
        if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 2>(
                        shl_4::<StdoutStream, SharedFunctionInfoInlineability>(
                            shl::<StdoutStream, 24>(
                                shl_shared_function_info_ref(
                                    shl::<StdoutStream, 17>(t.live(), rt::literal(b"Cannot consider \0")),
                                    shared,
                                ),
                                rt::literal(b" for inlining (reason: \0"),
                            ),
                            inlineability,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        return false;
    }
    if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            basic_ostream::shl(
                shl_feedback_vector_ref(
                    shl::<StdoutStream, 20>(
                        shl_shared_function_info_ref(
                            shl::<StdoutStream, 13>(t.live(), rt::literal(b"Considering \0")),
                            shared,
                        ),
                        rt::literal(b" for inlining with \0"),
                    ),
                    feedback_vector.deref(),
                ) as *mut basic_ostream,
                Some(endl),
            );
        }
    }
    true
}

pub unsafe fn can_consider_for_inlining_js_function_ref(broker: *mut JSHeapBroker, function: JSFunctionRef) -> bool {
    let feedback_cell = JSFunctionRef::raw_feedback_cell(&raw const function, broker);
    let result = can_consider_for_inlining(broker, feedback_cell);
    if result {
        check!(
            ObjectRef::equals(
                &JSFunctionRef::shared(&raw const function, broker).base.base,
                FeedbackCellRef::shared_function_info(&raw const feedback_cell, broker).value().base.base
            ),
            c"function.shared(broker).equals( feedback_cell.shared_function_info(broker).value())"
        );
    }
    result
}

impl JSInliningHeuristic {
    pub unsafe fn collect_functions(
        this: *mut Self,
        node: *mut Node,
        functions_size: i32,
    ) -> JSInliningHeuristicCandidate {
        let callee = Node::input_at(node, 0);
        let mut out = JSInliningHeuristicCandidate::new();
        out.node = node;
        let m = HeapObjectMatcherImpl::new(callee);
        if ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
            && ObjectRef::is_js_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base)
        {
            let function =
                ObjectRef::as_js_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base);
            out.functions[0] = OptionalRef::<JSFunctionRef>::from_ref_js_function_ref(function);
            if can_consider_for_inlining_js_function_ref(Self::broker(this), function) {
                out.bytecode[0] = OptionalRef::<BytecodeArrayRef>::from_ref_bytecode_array_ref(
                    SharedFunctionInfoRef::get_bytecode_array(
                        &JSFunctionRef::shared(&raw const function, Self::broker(this)),
                        Self::broker(this),
                    ),
                );
                out.num_functions = 1;
                out.has_heapnumber_params = has_heap_number_input_or_output(node);
                return out;
            }
        }
        if m.base.base.is_phi() {
            let value_input_count = Operator::value_input_count(Node::op(m.base.base.node()));
            if value_input_count > functions_size {
                out.num_functions = 0;
                return out;
            }
            for n in 0..value_input_count {
                let m2 = HeapObjectMatcherImpl::new(Node::input_at(callee, n));
                if !ValueMatcherHeapObject::has_resolved_value(&raw const m2.base)
                    || !ObjectRef::is_js_function(&HeapObjectMatcherImpl::ref_(&raw const m2, Self::broker(this)).base)
                {
                    out.num_functions = 0;
                    return out;
                }
                *(&raw mut out.functions as *mut OptionalRef<JSFunctionRef>).offset(n as isize) =
                    OptionalRef::<JSFunctionRef>::from_ref_js_function_ref(ObjectRef::as_js_function(
                        &HeapObjectMatcherImpl::ref_(&raw const m2, Self::broker(this)).base,
                    ));
                let function =
                    (*(&raw mut out.functions as *mut OptionalRef<JSFunctionRef>).offset(n as isize)).value();
                if can_consider_for_inlining_js_function_ref(Self::broker(this), function) {
                    *(&raw mut out.bytecode as *mut OptionalRef<BytecodeArrayRef>).offset(n as isize) =
                        OptionalRef::<BytecodeArrayRef>::from_ref_bytecode_array_ref(
                            SharedFunctionInfoRef::get_bytecode_array(
                                &JSFunctionRef::shared(&raw const function, Self::broker(this)),
                                Self::broker(this),
                            ),
                        );
                }
            }
            out.num_functions = value_input_count;
            return out;
        }
        if m.base.base.is_check_closure() {
            let feedback_cell = make_ref_handle::<FeedbackCell, FeedbackCellRef>(
                Self::broker(this),
                feedback_cell_of(m.base.base.op()),
            );
            if can_consider_for_inlining(Self::broker(this), feedback_cell) {
                out.shared_info = OptionalRef::<SharedFunctionInfoRef>::from_ref_shared_function_info_ref(
                    FeedbackCellRef::shared_function_info(&raw const feedback_cell, Self::broker(this)).value(),
                );
                out.bytecode[0] = OptionalRef::<BytecodeArrayRef>::from_ref_bytecode_array_ref(
                    SharedFunctionInfoRef::get_bytecode_array(
                        ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(&mut out.shared_info.arrow()),
                        Self::broker(this),
                    ),
                );
            }
            out.num_functions = 1;
            return out;
        }
        if m.base.base.is_js_create_closure() {
            let n = JSCreateClosureNode::new(callee);
            let feedback_cell = JSCreateClosureNode::get_feedback_cell_ref_checked(&raw const n, Self::broker(this));
            if can_consider_for_inlining(Self::broker(this), feedback_cell) {
                out.shared_info = OptionalRef::<SharedFunctionInfoRef>::from_ref_shared_function_info_ref(
                    FeedbackCellRef::shared_function_info(&raw const feedback_cell, Self::broker(this)).value(),
                );
                out.bytecode[0] = OptionalRef::<BytecodeArrayRef>::from_ref_bytecode_array_ref(
                    SharedFunctionInfoRef::get_bytecode_array(
                        ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(&mut out.shared_info.arrow()),
                        Self::broker(this),
                    ),
                );
                check!(
                    ObjectRef::equals(
                        ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(&mut out.shared_info.arrow())
                            as *const ObjectRef,
                        n.shared_info().base.base
                    ),
                    c"out.shared_info->equals(n.shared_info())"
                );
            }
            out.num_functions = 1;
            return out;
        }
        out.num_functions = 0;
        out
    }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if matches!(Self::mode(this), JSInliningHeuristicMode::WasmWrappersOnly)
            || matches!(Self::mode(this), JSInliningHeuristicMode::WasmFullInlining)
        {
            if matches!(Node::opcode(node), IrOpcodeValue::JSWasmCall) {
                return JSInliner::reduce_js_wasm_call(&raw mut (*this).inliner, node);
            }
            return Reducer::no_change();
        }
        if !IrOpcode::is_inlinee_opcode(Node::opcode(node)) {
            return Reducer::no_change();
        }
        // Check if we already saw that {node} before, and if so, just skip it.
        if ne_tree_const_iterator::<u32, __tree_node_2<u32>>(
            SetU32ZoneAllocator::find::<__tree_node_2<u32>, (), ()>(&raw mut (*this).seen.base, &Node::id(node)),
            SetU32ZoneAllocator::end_2(&raw mut (*this).seen.base),
        ) {
            return Reducer::no_change();
        }
        // Check if the {node} is an appropriate candidate for inlining.
        let mut candidate = Self::collect_functions(this, node, Self::MAX_CALL_POLYMORPHISM);
        if candidate.num_functions == 0 {
            return Reducer::no_change();
        }
        let mut can_inline_candidate = false;
        let mut candidate_is_small = true;
        candidate.total_size = 0;
        let frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        let frame_info = frame_state.frame_state_info();
        let mut frame_shared_info = Handle::<SharedFunctionInfo>::new();
        let mut i: i32 = 0;
        while i < candidate.num_functions {
            'next: {
                if !(*(&raw mut candidate.bytecode as *mut OptionalRef<BytecodeArrayRef>).offset(i as isize))
                    .has_value()
                {
                    *(&raw mut candidate.can_inline_function as *mut bool).offset(i as isize) = false;
                    break 'next;
                }
                let shared: SharedFunctionInfoRef =
                    if (*(&raw mut candidate.functions as *mut OptionalRef<JSFunctionRef>).offset(i as isize))
                        .has_value()
                    {
                        JSFunctionRef::shared(
                            &(*(&raw mut candidate.functions as *mut OptionalRef<JSFunctionRef>).offset(i as isize))
                                .value(),
                            Self::broker(this),
                        )
                    } else {
                        candidate.shared_info.value()
                    };
                *(&raw mut candidate.can_inline_function as *mut bool).offset(i as isize) =
                    (*(&raw mut candidate.bytecode as *mut OptionalRef<BytecodeArrayRef>).offset(i as isize))
                        .has_value();
                // Because of concurrent optimization, optimization of the inlining
                // candidate could have been disabled meanwhile.
                // JSInliner will check this again and not actually inline the function in
                // this case.
                check_implies!(*(&raw mut candidate.can_inline_function as *mut bool).offset(i as isize), SharedFunctionInfoRef::is_inlineable(&raw const shared, CodeKind::TURBOFAN_JS, Self::broker(this)) || eq::<SharedFunctionInfoInlineability>(SharedFunctionInfoRef::get_inlineability(&raw const shared, CodeKind::TURBOFAN_JS, Self::broker(this)), any_of::<SharedFunctionInfoInlineability>::new(&SharedFunctionInfoInlineability::HasOptimizationDisabled, &SharedFunctionInfoInlineability::MayContainBreakPoints)), c"candidate.can_inline_function[i] implies shared.IsInlineable(CodeKind::TURBOFAN_JS, broker()) || shared.GetInlineability(CodeKind::TURBOFAN_JS, broker()) == turboshaft::any_of(SharedFunctionInfo::kHasOptimizationDisabled, SharedFunctionInfo::kMayContainBreakPoints)");
                // Do not allow direct recursion i.e. f() -> f(). We still allow indirect
                // recursion like f() -> g() -> f(). The indirect recursion is helpful in
                // cases where f() is a small dispatch function that calls the appropriate
                // function. In the case of direct recursion, we only have some static
                // information for the first level of inlining and it may not be that useful
                // to just inline one level in recursive calls. In some cases like tail
                // recursion we may benefit from recursive inlining, if we have additional
                // analysis that converts them to iterative implementations. Though it is
                // not obvious if such an analysis is needed.
                if FrameStateInfo::shared_info(frame_info).to_handle(&raw mut frame_shared_info) && {
                    let a = SharedFunctionInfoRef::object(&raw const shared);
                    frame_shared_info.equals(a)
                } {
                    if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
                        {
                            rt::temp!(t, StdoutStream);
                            StdoutStream::construct(t.p());
                            basic_ostream::shl(
                                shl::<StdoutStream, 32>(
                                    shl_2::<StdoutStream, *const i8, CharTraitsI8>(
                                        shl::<StdoutStream, 2>(
                                            shl_3::<StdoutStream, u32>(
                                                shl::<StdoutStream, 28>(
                                                    t.live(),
                                                    rt::literal(b"Not considering call site #\0"),
                                                ),
                                                Node::id(node),
                                            ),
                                            rt::literal(b":\0"),
                                        ),
                                        Operator::mnemonic(Node::op(node)),
                                    ),
                                    rt::literal(b", because of recursive inlining\0"),
                                ) as *mut basic_ostream,
                                Some(endl),
                            );
                        }
                    }
                    *(&raw mut candidate.can_inline_function as *mut bool).offset(i as isize) = false;
                }
                if *(&raw mut candidate.can_inline_function as *mut bool).offset(i as isize) {
                    can_inline_candidate = true;
                    let bytecode = (*(&raw mut candidate.bytecode as *mut OptionalRef<BytecodeArrayRef>)
                        .offset(i as isize))
                    .value();
                    let v = BytecodeArrayRef::length(&raw const bytecode);
                    candidate.total_size = candidate.total_size.wrapping_add(v);
                    let v_2 = BytecodeArrayRef::length(&raw const bytecode);
                    candidate.own_size = candidate.own_size.wrapping_add(v_2);
                    let mut inlined_bytecode_size: u32 = 0;
                    let function =
                        *(&raw mut candidate.functions as *mut OptionalRef<JSFunctionRef>).offset(i as isize);
                    if function.to_bool() {
                        let code = JSFunctionRef::code(
                            ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut function.arrow()),
                            Self::broker(this),
                        );
                        if code.to_bool() {
                            inlined_bytecode_size = CodeRef::get_inlined_bytecode_size(
                                ArrowOperatorHelper::<CodeRef>::arrow(&mut code.arrow()),
                            );
                            candidate.total_size = candidate.total_size.wrapping_add(inlined_bytecode_size as i32);
                        }
                    }
                    let mut this_function_small = false;
                    if is_small(
                        BytecodeArrayRef::length(&raw const bytecode).wrapping_add(inlined_bytecode_size as i32),
                    ) {
                        this_function_small = true;
                    } else if candidate.has_heapnumber_params
                        && is_small_with_heap_number_param(BytecodeArrayRef::length(&raw const bytecode))
                    {
                        this_function_small = true;
                    }
                    candidate_is_small = candidate_is_small && this_function_small;
                }
            }
            i += 1;
        }
        if !can_inline_candidate {
            return Reducer::no_change();
        }
        // Gather feedback on how often this call site has been hit before.
        if matches!(Node::opcode(node), IrOpcodeValue::JSCall) {
            let p = *call_parameters_of(Node::op(node));
            candidate.frequency = *CallParameters::frequency(&raw const p);
        } else {
            let p = *construct_parameters_of(Node::op(node));
            candidate.frequency = *ConstructParameters::frequency(&raw const p);
        }
        // Don't consider a {candidate} whose frequency is below the
        // threshold, i.e. a call site that is only hit once every N
        // invocations of the caller.
        if candidate.frequency.is_known()
            && (candidate.frequency.value() as f64) < (*V8_FLAGS.p()).min_inlining_frequency.to_f64()
        {
            return Reducer::no_change();
        }
        // Found a candidate. Insert it into the set of seen nodes s.t. we don't
        // revisit in the future. Note this insertion happens here and not earlier in
        // order to make inlining decisions order-independent. A node may not be a
        // candidate when first seen, but later reductions may turn it into a valid
        // candidate. In that case, the node should be revisited by
        // JSInliningHeuristic.
        SetU32ZoneAllocator::insert_move_move_2::<__tree_node_2<u32>, (), (), ()>(
            &raw mut (*this).seen.base,
            &mut Node::id(node),
        );
        // Forcibly inline small functions here. In the case of polymorphic inlining
        // candidate_is_small is set only when all functions are small.
        if candidate_is_small && (*this).total_ignored_bytecode_size < (*this).max_inlined_bytecode_size_small_total {
            if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl_2::<StdoutStream, *const i8, CharTraitsI8>(
                            shl::<StdoutStream, 2>(
                                shl_3::<StdoutStream, u32>(
                                    shl::<StdoutStream, 42>(
                                        t.live(),
                                        rt::literal(b"Inlining small function(s) at call site #\0"),
                                    ),
                                    Node::id(node),
                                ),
                                rt::literal(b":\0"),
                            ),
                            Operator::mnemonic(Node::op(node)),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return Self::inline_candidate(this, &raw const candidate, true);
        }
        if (*this).total_inlined_bytecode_size >= (*this).max_inlined_bytecode_size_absolute {
            return Reducer::no_change();
        }
        // In the general case we remember the candidate for later.
        SetJSInliningHeuristicCandidate::insert_6(&raw mut (*this).candidates.base, &raw const candidate);
        Reducer::no_change()
    }

    /// Processes the list of candidates gathered while the reducer was running,
    /// and inlines call sites that the heuristic determines to be important.
    pub unsafe fn finalize(this: *mut Self) {
        if SetJSInliningHeuristicCandidate::empty(&raw const (*this).candidates.base) {
            // Nothing to do without candidates.
            return;
        }
        if (*V8_FLAGS.p()).trace_turbo_inlining.to_bool() {
            Self::print_candidates(this);
        }
        // We inline at most one candidate in every iteration of the fixpoint.
        // This is to ensure that we don't consume the full inlining budget
        // on things that aren't called very often.
        // TODO(bmeurer): Use std::priority_queue instead of std::set here.
        while !SetJSInliningHeuristicCandidate::empty(&raw const (*this).candidates.base) {
            let i = SetJSInliningHeuristicCandidate::begin(&raw mut (*this).candidates.base);
            let candidate =
                *TreeConstIteratorJSInliningHeuristicCandidate::deref::<JSInliningHeuristicCandidate>(&raw const i);
            SetJSInliningHeuristicCandidate::erase::<
                __tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>,
                (),
            >(&raw mut (*this).candidates.base, i);
            // Ignore this candidate if it's no longer valid.
            if !IrOpcode::is_inlinee_opcode(Node::opcode(candidate.node)) {
                continue;
            }
            if Node::is_dead(candidate.node) {
                continue;
            }
            // We re-check has_heap_number_input_or_output because the inputs/outputs of this
            // function could have previously been function calls that now have been
            // inlined and thusly revealed HeapNumbers.
            if has_heap_number_input_or_output(candidate.node)
                && is_small_with_heap_number_param(candidate.own_size)
                && (*this).total_ignored_bytecode_size < (*this).max_inlined_bytecode_size_small_total
            {
                let reduction = Self::inline_candidate(this, &raw const candidate, true);
                if reduction.changed() {
                    return;
                }
            }
            // Make sure we have some extra budget left, so that any small functions
            // exposed by this function would be given a chance to inline.
            let size_of_candidate =
                candidate.total_size as f64 * (*V8_FLAGS.p()).reserve_inline_budget_scale_factor.to_f64();
            let total_size = (*this).total_inlined_bytecode_size.wrapping_add(rt::f64_to_i32(size_of_candidate));
            if total_size > (*this).max_inlined_bytecode_size_cumulative {
                OptimizedCompilationInfo::set_could_not_inline_all_candidates((*this).info);
                // Try if any smaller functions are available to inline.
                continue;
            }
            let reduction = Self::inline_candidate(this, &raw const candidate, false);
            if reduction.changed() {
                return;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAndIndex {
    pub node: *mut Node,
    pub index: i32,
}

pub unsafe fn collect_state_values_owned_uses(
    node: *mut Node,
    state_values: *mut Node,
    uses_buffer: *mut NodeAndIndex,
    use_count: *mut usize,
    max_uses: usize,
) -> bool {
    if matches!(Node::opcode(state_values), IrOpcodeValue::DeadValue) {
        return false;
    }
    // Only accumulate states that are not shared with other users.
    if Node::use_count(state_values) > 1 {
        return true;
    }
    let mut i: i32 = 0;
    while i < Node::input_count(state_values) {
        let input = Node::input_at(state_values, i);
        if matches!(Node::opcode(input), IrOpcodeValue::StateValues) {
            if !collect_state_values_owned_uses(node, input, uses_buffer, use_count, max_uses) {
                return false;
            }
        } else if input == node {
            if *use_count >= max_uses {
                return false;
            }
            *uses_buffer.add(*use_count) = NodeAndIndex { node: state_values, index: i };
            *use_count = (*use_count).wrapping_add(1);
        }
        i += 1;
    }
    true
}

impl JSInliningHeuristic {
    pub unsafe fn duplicate_state_values_and_rename(
        this: *mut Self,
        state_values: *mut Node,
        from: *mut Node,
        to: *mut Node,
        mode: StateCloneMode,
    ) -> *mut Node {
        // Only rename in states that are not shared with other users. This needs to
        // be in sync with the condition in {collect_state_values_owned_uses}.
        let mut copy: *mut Node = if matches!(mode, StateCloneMode::ChangeInPlace) && Node::use_count(state_values) <= 1
        {
            state_values
        } else {
            std::ptr::null_mut::<Node>()
        };
        let mut i: i32 = 0;
        while i < Node::input_count(state_values) {
            let input = Node::input_at(state_values, i);
            let processed: *mut Node = if matches!(Node::opcode(input), IrOpcodeValue::StateValues) {
                Self::duplicate_state_values_and_rename(this, input, from, to, mode)
            } else if input == from {
                to
            } else {
                input
            };
            if processed != input {
                if copy.is_null() {
                    copy = TFGraph::clone_node(Self::graph(this), state_values);
                }
                Node::replace_input(copy, i, processed);
            }
            i += 1;
        }
        if !copy.is_null() { copy } else { state_values }
    }
}

pub unsafe fn collect_frame_state_unique_uses(
    node: *mut Node,
    frame_state: FrameState,
    uses_buffer: *mut NodeAndIndex,
    use_count: *mut usize,
    max_uses: usize,
) -> bool {
    // Only accumulate states that are not shared with other users.
    if Node::use_count(frame_state.base.base.arrow()) > 1 {
        return true;
    }
    if frame_state.stack() == node {
        if *use_count >= max_uses {
            return false;
        }
        *uses_buffer.add(*use_count) =
            NodeAndIndex { node: frame_state.base.base.to_node_ptr(), index: FrameState::FRAME_STATE_STACK_INPUT };
        *use_count = (*use_count).wrapping_add(1);
    }
    if !collect_state_values_owned_uses(node, frame_state.locals(), uses_buffer, use_count, max_uses) {
        return false;
    }
    true
}

impl JSInliningHeuristic {
    pub unsafe fn duplicate_frame_state_and_rename(
        this: *mut Self,
        frame_state: FrameState,
        from: *mut Node,
        to: *mut Node,
        mode: StateCloneMode,
    ) -> FrameState {
        // Only rename in states that are not shared with other users. This needs to
        // be in sync with the condition in {duplicate_frame_state_and_rename}.
        if Node::use_count(frame_state.base.base.arrow()) > 1 {
            return frame_state;
        }
        let mut copy: *mut Node = if matches!(mode, StateCloneMode::ChangeInPlace) {
            frame_state.base.base.to_node_ptr()
        } else {
            std::ptr::null_mut::<Node>()
        };
        if frame_state.stack() == from {
            if copy.is_null() {
                copy = TFGraph::clone_node(Self::graph(this), frame_state.base.base.to_node_ptr());
            }
            Node::replace_input(copy, FrameState::FRAME_STATE_STACK_INPUT, to);
        }
        let locals = frame_state.locals();
        let new_locals = Self::duplicate_state_values_and_rename(this, locals, from, to, mode);
        if new_locals != locals {
            if copy.is_null() {
                copy = TFGraph::clone_node(Self::graph(this), frame_state.base.base.to_node_ptr());
            }
            Node::replace_input(copy, FrameState::FRAME_STATE_LOCALS_INPUT, new_locals);
        }
        if !copy.is_null() { FrameState::new(copy) } else { frame_state }
    }

    pub unsafe fn try_reuse_dispatch(
        this: *mut Self,
        node: *mut Node,
        callee: *mut Node,
        if_successes: *mut *mut Node,
        calls: *mut *mut Node,
        inputs: *mut *mut Node,
        input_count: i32,
        num_calls: *mut i32,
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
        if !matches!(Node::opcode(callee), IrOpcodeValue::Phi) {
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
        let mut checkpoint: *mut Node = std::ptr::null_mut::<Node>();
        let mut effect = NodeProperties::get_effect_input(node, 0);
        if matches!(Node::opcode(effect), IrOpcodeValue::Checkpoint) {
            checkpoint = effect;
            if NodeProperties::get_control_input(checkpoint, 0) != merge {
                return false;
            }
            effect = NodeProperties::get_effect_input(effect, 0);
        }
        if !matches!(Node::opcode(effect), IrOpcodeValue::EffectPhi) {
            return false;
        }
        if NodeProperties::get_control_input(effect, 0) != merge {
            return false;
        }
        let effect_phi = effect;
        // The effect phi, the callee, the call and the checkpoint must be the only
        // users of the merge.
        let range = Node::uses(merge);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let merge_use = begin.deref();
            if merge_use != effect_phi && merge_use != callee && merge_use != node && merge_use != checkpoint {
                return false;
            }
            UsesConstIterator::inc(&raw mut begin);
        }
        // The effect phi must be only used by the checkpoint or the call.
        let range_2 = Node::uses(effect_phi);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let effect_phi_use = begin_2.deref();
            if effect_phi_use != node && effect_phi_use != checkpoint {
                return false;
            }
            UsesConstIterator::inc(&raw mut begin_2);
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
        let mut checkpoint_state: *mut Node = std::ptr::null_mut::<Node>();
        if !checkpoint.is_null() {
            checkpoint_state = NodeProperties::get_frame_state_input(checkpoint);
            // {checkpoint} may still be on the GraphReducer stack while its FrameState
            // input has already been replaced with DeadValue by DeadCodeElimination.
            if !matches!(Node::opcode(checkpoint_state), IrOpcodeValue::FrameState) {
                return false;
            }
            if !collect_frame_state_unique_uses(
                callee,
                FrameState::new(checkpoint_state),
                replaceable_uses as *mut NodeAndIndex,
                &raw mut replaceable_uses_count,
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
            replaceable_uses as *mut NodeAndIndex,
            &raw mut replaceable_uses_count,
            max_uses,
        ) {
            return false;
        }
        // Bail out if there is a use of {callee} that is not reachable from 1, 2
        // and 3.
        let range_3 = Node::use_edges(callee);
        let mut begin_3 = range_3.begin();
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
                    if (*(replaceable_uses as *mut NodeAndIndex).add(i)).node == edge.from()
                        && (*(replaceable_uses as *mut NodeAndIndex).add(i)).index == edge.index()
                    {
                        found = true;
                        break;
                    }
                }
                if !found {
                    return false;
                }
            }
            UseEdgesIterator::inc(&raw mut begin_3);
        }
        *num_calls = Operator::value_input_count(Node::op(callee));
        // Clone the call and the framestate, including the uniquely reachable
        // state values, making sure that we replace the phi with the constant.
        let mut i: i32 = 0;
        while i < *num_calls {
            // Clone the calls for each branch.
            // We need to specialize the calls to the correct target, effect, and
            // control. We also need to duplicate the checkpoint and the lazy
            // frame state, and change all the uses of the callee to the constant
            // callee.
            let target = Node::input_at(callee, i);
            let mut effect_phi_effect = Node::input_at(effect_phi, i);
            let control = Node::input_at(merge, i);
            if !checkpoint.is_null() {
                // Duplicate the checkpoint.
                let new_checkpoint_state = Self::duplicate_frame_state_and_rename(
                    this,
                    FrameState::new(checkpoint_state),
                    callee,
                    target,
                    if i == (*num_calls).wrapping_sub(1) {
                        StateCloneMode::ChangeInPlace
                    } else {
                        StateCloneMode::CloneState
                    },
                );
                effect_phi_effect = TFGraph::new_node_node_node_operator_2(
                    Self::graph(this),
                    Node::op(checkpoint),
                    new_checkpoint_state,
                    effect_phi_effect,
                    control,
                );
            }
            // Duplicate the call.
            let new_lazy_frame_state = Self::duplicate_frame_state_and_rename(
                this,
                frame_state,
                callee,
                target,
                if i == (*num_calls).wrapping_sub(1) {
                    StateCloneMode::ChangeInPlace
                } else {
                    StateCloneMode::CloneState
                },
            );
            *inputs.add(0) = target;
            *inputs.offset(input_count.wrapping_sub(3) as isize) = new_lazy_frame_state.base.base.to_node_ptr();
            *inputs.offset(input_count.wrapping_sub(2) as isize) = effect_phi_effect;
            *inputs.offset(input_count.wrapping_sub(1) as isize) = control;
            let p = if_successes.offset(i as isize);
            *p = TFGraph::new_node_with_input_count(Self::graph(this), Node::op(node), input_count, inputs, false);
            *calls.offset(i as isize) = *p;
            i += 1;
        }
        // Mark the control inputs dead, so that we can kill the merge.
        Node::replace_input(
            node,
            input_count.wrapping_sub(1),
            MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph),
        );
        Node::replace_input(callee, *num_calls, MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph));
        Node::replace_input(effect_phi, *num_calls, MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph));
        if !checkpoint.is_null() {
            Node::replace_input(checkpoint, 2, MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph));
        }
        Node::kill(merge);
        true
    }

    pub unsafe fn create_or_reuse_dispatch(
        this: *mut Self,
        node: *mut Node,
        callee: *mut Node,
        candidate: *const JSInliningHeuristicCandidate,
        if_successes: *mut *mut Node,
        calls: *mut *mut Node,
        inputs: *mut *mut Node,
        input_count: i32,
        num_calls: *mut i32,
    ) {
        let _position = rt::scoped(SourcePositionTableScope::new(
            (*this).source_positions,
            SourcePositionTable::get_source_position((*this).source_positions, node),
        ));
        if Self::try_reuse_dispatch(this, node, callee, if_successes, calls, inputs, input_count, num_calls) {
            return;
        }
        let mut fallthrough_control = NodeProperties::get_control_input(node, 0);
        *num_calls = (*candidate).num_functions;
        // Create the appropriate control flow to dispatch to the cloned calls.
        let mut i: i32 = 0;
        while i < *num_calls {
            // TODO(2206): Make comparison be based on underlying SharedFunctionInfo
            // instead of the target JSFunction reference directly.
            let target = JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                (*(&raw const (*candidate).functions as *const OptionalRef<JSFunctionRef>).offset(i as isize))
                    .value()
                    .base
                    .base
                    .base
                    .base,
                Self::broker(this),
            );
            if i != (*num_calls).wrapping_sub(1) {
                let check = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    callee,
                    target,
                );
                let branch = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
                    check,
                    fallthrough_control,
                );
                fallthrough_control = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_false(Self::common(this)),
                    branch,
                );
                *if_successes.offset(i as isize) = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_true(Self::common(this)),
                    branch,
                );
            } else {
                *if_successes.offset(i as isize) = fallthrough_control;
            }
            // Clone the calls for each branch.
            // The first input to the call is the actual target (which we specialize
            // to the known {target}); the last input is the control dependency.
            // We also specialize the new.target of JSConstruct {node}s if it refers
            // to the same node as the {node}'s target input, so that we can later
            // properly inline the JSCreate operations.
            if matches!(Node::opcode(node), IrOpcodeValue::JSConstruct) {
                // TODO(jgruber, v8:10675): This branch seems unreachable.
                if *inputs.offset(JSConstructNodeBaseVtable::<1004>::target_index() as isize)
                    == *inputs.offset(JSConstructNodeBaseVtable::<1004>::new_target_index() as isize)
                {
                    *inputs.offset(JSConstructNodeBaseVtable::<1004>::new_target_index() as isize) = target;
                }
            }
            *inputs.offset(JSCallOrConstructNode::target_index() as isize) = target;
            *inputs.offset(input_count.wrapping_sub(1) as isize) = *if_successes.offset(i as isize);
            let p = if_successes.offset(i as isize);
            *p = TFGraph::new_node_with_input_count(Self::graph(this), Node::op(node), input_count, inputs, false);
            *calls.offset(i as isize) = *p;
            i += 1;
        }
    }

    pub unsafe fn inline_candidate(
        this: *mut Self,
        candidate: *const JSInliningHeuristicCandidate,
        small_function: bool,
    ) -> Reduction {
        let mut num_calls = (*candidate).num_functions;
        let node = (*candidate).node;
        if num_calls == 1 {
            let reduction = JSInliner::reduce_js_call(&raw mut (*this).inliner, node);
            if reduction.changed() {
                if small_function {
                    let v = BytecodeArrayRef::length(&(*candidate).bytecode[0].value());
                    (*this).total_ignored_bytecode_size = (*this).total_ignored_bytecode_size.wrapping_add(v);
                } else {
                    let v = BytecodeArrayRef::length(&(*candidate).bytecode[0].value());
                    (*this).total_inlined_bytecode_size = (*this).total_inlined_bytecode_size.wrapping_add(v);
                }
            }
            return reduction;
        }
        // Expand the JSCall/JSConstruct node to a subgraph first if
        // we have multiple known target functions.
        rt::local!(calls, [*mut Node; (Self::MAX_CALL_POLYMORPHISM + 1) as usize]);
        let mut if_successes = rt::room!([*mut Node; Self::MAX_CALL_POLYMORPHISM as usize]);
        let callee = NodeProperties::get_value_input(node, 0);
        // Re-collect functions from the live node to check for mutations. This
        // should be rare, but can still happen if the callee has been mutated
        // in-place following another inlining.
        let mut current_candidate = Self::collect_functions(this, node, Self::MAX_CALL_POLYMORPHISM);
        if current_candidate.num_functions != (*candidate).num_functions {
            // Transitioned from Phi to non-phi or vice versa, or a phi changed input
            // count.
            // TODO(dmercadier): transitioning from Phi to non-phi is actually
            // something for which we should probably still inline.. Maybe we could
            // re-queue the candidate or something like that.
            return Reducer::no_change();
        }
        for i in 0..(*candidate).num_functions {
            if !heap_refs::eq::<JSFunctionRef>(
                *(&raw mut current_candidate.functions as *mut OptionalRef<JSFunctionRef>).offset(i as isize),
                *(&raw const (*candidate).functions as *const OptionalRef<JSFunctionRef>).offset(i as isize),
            ) {
                // A phi input changed.
                return Reducer::no_change();
            }
        }
        // Setup the inputs for the cloned call nodes.
        let input_count = Node::input_count(node);
        let inputs = Zone::allocate_array::<*mut Node>(TFGraph::zone(Self::graph(this)), input_count as usize);
        for i in 0..input_count {
            *inputs.offset(i as isize) = Node::input_at(node, i);
        }
        // Create the appropriate control flow to dispatch to the cloned calls.
        Self::create_or_reuse_dispatch(
            this,
            node,
            callee,
            candidate,
            &raw mut if_successes as *mut *mut Node,
            calls as *mut *mut Node,
            inputs,
            input_count,
            &raw mut num_calls,
        );
        // Check if we have an exception projection for the call {node}.
        let mut if_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::is_exceptional_call(node, &raw mut if_exception) {
            rt::local!(if_exceptions, [*mut Node; (Self::MAX_CALL_POLYMORPHISM + 1) as usize]);
            let mut i: i32 = 0;
            while i < num_calls {
                *(&raw mut if_successes as *mut *mut Node).offset(i as isize) = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_success(Self::common(this)),
                    *(calls as *mut *mut Node).offset(i as isize),
                );
                *(if_exceptions as *mut *mut Node).offset(i as isize) = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_exception(Self::common(this)),
                    *(calls as *mut *mut Node).offset(i as isize),
                    *(calls as *mut *mut Node).offset(i as isize),
                );
                i += 1;
            }
            // Morph the {if_exception} projection into a join.
            let exception_control = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), num_calls),
                num_calls,
                if_exceptions as *const *mut Node,
                false,
            );
            *(if_exceptions as *mut *mut Node).offset(num_calls as isize) = exception_control;
            let exception_effect = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), num_calls),
                num_calls.wrapping_add(1),
                if_exceptions as *const *mut Node,
                false,
            );
            let exception_value = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, num_calls),
                num_calls.wrapping_add(1),
                if_exceptions as *const *mut Node,
                false,
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                if_exception,
                exception_value,
                exception_effect,
                exception_control,
            );
        }
        // Morph the original call site into a join of the dispatched call sites.
        let control = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), num_calls),
            num_calls,
            &raw mut if_successes as *const *mut Node,
            false,
        );
        *(calls as *mut *mut Node).offset(num_calls as isize) = control;
        let effect = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), num_calls),
            num_calls.wrapping_add(1),
            calls as *const *mut Node,
            false,
        );
        let value = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, num_calls),
            num_calls.wrapping_add(1),
            calls as *const *mut Node,
            false,
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
        // Inline the individual, cloned call sites.
        let mut i: i32 = 0;
        while i < num_calls && (*this).total_inlined_bytecode_size < (*this).max_inlined_bytecode_size_absolute {
            if *(&raw const (*candidate).can_inline_function as *const bool).offset(i as isize)
                && (small_function
                    || (*this).total_inlined_bytecode_size < (*this).max_inlined_bytecode_size_cumulative)
            {
                let call = *(calls as *mut *mut Node).offset(i as isize);
                let reduction = JSInliner::reduce_js_call(&raw mut (*this).inliner, call);
                if reduction.changed() {
                    if small_function {
                        let v = BytecodeArrayRef::length(
                            &(*(&raw const (*candidate).bytecode as *const OptionalRef<BytecodeArrayRef>)
                                .offset(i as isize))
                            .value(),
                        );
                        (*this).total_ignored_bytecode_size = (*this).total_ignored_bytecode_size.wrapping_add(v);
                    } else {
                        let v = BytecodeArrayRef::length(ArrowOperatorHelper::<BytecodeArrayRef>::arrow(
                            &mut (*(&raw const (*candidate).bytecode as *const OptionalRef<BytecodeArrayRef>)
                                .offset(i as isize))
                            .arrow(),
                        ));
                        (*this).total_inlined_bytecode_size = (*this).total_inlined_bytecode_size.wrapping_add(v);
                    }
                    // Killing the call node is not strictly necessary, but it is safer to
                    // make sure we do not resurrect the node.
                    Node::kill(call);
                }
            }
            i += 1;
        }
        AdvancedReducer::replace(value)
    }
}

impl CandidateCompare {
    pub unsafe fn call(
        this: *const Self,
        left: *const JSInliningHeuristicCandidate,
        right: *const JSInliningHeuristicCandidate,
    ) -> bool {
        let inline_left_first = true;
        let inline_right_first = false;
        if (*right).frequency.is_unknown() {
            if (*left).frequency.is_unknown() {
                // If left and right are both unknown then the ordering is indeterminate,
                // which breaks strict weak ordering requirements, so we fall back to the
                // node id as a tie breaker.
                if (*left).total_size < (*right).total_size {
                    return inline_left_first;
                } else if (*left).total_size > (*right).total_size {
                    return inline_right_first;
                } else {
                    return Node::id((*left).node) > Node::id((*right).node);
                }
            } else {
                return inline_left_first;
            }
        } else if (*left).frequency.is_unknown() {
            return inline_right_first;
        }
        let left_score = (*left).frequency.value() / (*left).total_size as f32;
        let right_score = (*right).frequency.value() / (*right).total_size as f32;
        if left_score > right_score {
            inline_left_first
        } else if left_score < right_score {
            inline_right_first
        } else {
            Node::id((*left).node) > Node::id((*right).node)
        }
    }
}

impl JSInliningHeuristic {
    /// Dumps candidates to console.
    pub unsafe fn print_candidates(this: *mut Self) {
        rt::object!(os = StdoutStream::construct());
        basic_ostream::shl(
            print_str(
                basic_ostream::shl_usize(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(
                                basic_ostream::shl_i32(
                                    print_str(os as *mut basic_ostream, c"Budget used: ".as_ptr()),
                                    (*this).total_inlined_bytecode_size,
                                ),
                                c"/".as_ptr(),
                            ),
                            (*this).max_inlined_bytecode_size_cumulative,
                        ),
                        c" -- ".as_ptr(),
                    ),
                    SetJSInliningHeuristicCandidate::size(&raw const (*this).candidates.base),
                ),
                c" candidate(s) for inlining:".as_ptr(),
            ),
            Some(endl),
        );
        let mut begin = SetJSInliningHeuristicCandidate::begin(&raw mut (*this).candidates.base);
        let end = SetJSInliningHeuristicCandidate::end(&raw mut (*this).candidates.base);
        while ne_tree_const_iterator::<
            JSInliningHeuristicCandidate,
            __tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>,
        >(begin, end)
        {
            let candidate =
                TreeConstIteratorJSInliningHeuristicCandidate::deref::<JSInliningHeuristicCandidate>(&raw const begin);
            basic_ostream::shl(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            print_str(
                                basic_ostream::shl_bool(
                                    print_str(
                                        print_call_frequency(
                                            print_str(
                                                basic_ostream::shl_u32(
                                                    print_str(
                                                        print_str(
                                                            print_str(
                                                                os as *mut basic_ostream,
                                                                c"- candidate: ".as_ptr(),
                                                            ),
                                                            Operator::mnemonic(Node::op((*candidate).node)),
                                                        ),
                                                        c" node #".as_ptr(),
                                                    ),
                                                    Node::id((*candidate).node),
                                                ),
                                                c" with frequency ".as_ptr(),
                                            ),
                                            &raw const (*candidate).frequency,
                                        ),
                                        c", has_heapnum_param:".as_ptr(),
                                    ),
                                    (*candidate).has_heapnumber_params,
                                ),
                                rt::EMPTY.as_ptr(),
                            ),
                            c", ".as_ptr(),
                        ),
                        (*candidate).num_functions,
                    ),
                    c" target(s):".as_ptr(),
                ),
                Some(endl),
            );
            let mut i: i32 = 0;
            while i < (*candidate).num_functions {
                let shared: SharedFunctionInfoRef =
                    if (*(&raw const (*candidate).functions as *const OptionalRef<JSFunctionRef>).offset(i as isize))
                        .has_value()
                    {
                        JSFunctionRef::shared(
                            ArrowOperatorHelper::<JSFunctionRef>::arrow(
                                &mut (*(&raw const (*candidate).functions as *const OptionalRef<JSFunctionRef>)
                                    .offset(i as isize))
                                .arrow(),
                            ),
                            Self::broker(this),
                        )
                    } else {
                        (*candidate).shared_info.value()
                    };
                print_object_ref(print_str(os as *mut basic_ostream, c"  - target: ".as_ptr()), shared.base.base);
                if (*(&raw const (*candidate).bytecode as *const OptionalRef<BytecodeArrayRef>).offset(i as isize))
                    .has_value()
                {
                    basic_ostream::shl_i32(
                        print_str(os as *mut basic_ostream, c", bytecode size: ".as_ptr()),
                        BytecodeArrayRef::length(ArrowOperatorHelper::<BytecodeArrayRef>::arrow(
                            &mut (*(&raw const (*candidate).bytecode as *const OptionalRef<BytecodeArrayRef>)
                                .offset(i as isize))
                            .arrow(),
                        )),
                    );
                    let function =
                        *(&raw const (*candidate).functions as *const OptionalRef<JSFunctionRef>).offset(i as isize);
                    if function.to_bool() {
                        let code = JSFunctionRef::code(
                            ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut function.arrow()),
                            Self::broker(this),
                        );
                        if code.to_bool() {
                            let inlined_bytecode_size =
                                CodeRef::get_inlined_bytecode_size(ArrowOperatorHelper::<CodeRef>::arrow(
                                    &mut code.arrow(),
                                ));
                            if inlined_bytecode_size > 0 {
                                basic_ostream::shl_u32(
                                    print_str(
                                        os as *mut basic_ostream,
                                        c", existing opt code's inlined bytecode size: ".as_ptr(),
                                    ),
                                    inlined_bytecode_size,
                                );
                            }
                        }
                    }
                } else {
                    print_str(os as *mut basic_ostream, c", no bytecode".as_ptr());
                }
                basic_ostream::shl(os as *mut basic_ostream, Some(endl));
                i += 1;
            }
            TreeConstIteratorJSInliningHeuristicCandidate::inc(&raw mut begin);
        }
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies {
        JSHeapBroker::dependencies(Self::broker(this))
    }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}
