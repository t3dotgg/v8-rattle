// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-inlining-heuristic.cc, src/compiler/js-inlining-heuristic.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_FeedbackCellRef_0, op_shl_StdoutStream_FeedbackVectorRef_0,
    op_shl_StdoutStream_Inlineability_0, op_shl_StdoutStream_f868, op_shl_i8_array_ref, op_shl_i8_ptr_ref,
    op_shl_u32_ref,
};
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_Candidate_7836,
};
use crate::lib::set::{set_Candidate_04dc, set_u32_less_u32_ZoneAllocator_u32};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::machine_type::machine_representation;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, FrameState, branch_semantics};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTable_Scope};
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    BytecodeArrayRef, CodeRef, FeedbackCellRef, FeedbackVectorRef, JSFunctionRef, ObjectRef, OptionalRef,
    OptionalRef_ArrowOperatorHelper, SharedFunctionInfoRef, op_eq_T, op_shl,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_FeedbackCell};
use crate::src::compiler::js_inlining::JSInliner;
use crate::src::compiler::js_operator::{
    CallFrequency, CallParameters, CallParametersOf, ConstructParameters, ConstructParametersOf, JSCallOrConstructNode,
    JSConstructNodeBase, JSCreateClosureNode, op_shl_CallFrequency_ref,
};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Node, Node_UseEdges_iterator, Node_Uses_const_iterator};
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher_Handle_HeapObject_25};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{OpEqualTo_f64, OpHash_f64, OpParameter, Operator};
use crate::src::compiler::simplified_operator::{FeedbackCellOf, FieldAccessOf, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turboshaft::utils::{op_eq_Inlineability_3d39, turboshaft_any_of_2aecf};
use crate::src::copies::lib::tuple::__tuple_impl_960a;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::numbers::conversions::IsSmiDouble;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfo_Inlineability};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneSet_Candidate_CandidateCompare, ZoneSet_u32};

pub unsafe fn IsSmall(size: i32) -> bool { size <= (*v8_flags.p()).max_inlined_bytecode_size_small.to_i32() }

pub unsafe fn IsSmallWithHeapNumberParam(size: i32) -> bool {
    size <= (*v8_flags.p()).max_inlined_bytecode_size_small_with_heapnum_in_out.to_i32()
}

pub unsafe fn HasNumberInputsAndOutputs(opcode: IrOpcode_Value) -> bool {
    match opcode {
        IrOpcode::kSpeculativeNumberAdd
        | IrOpcode::kSpeculativeNumberSubtract
        | IrOpcode::kSpeculativeNumberMultiply
        | IrOpcode::kSpeculativeNumberPow
        | IrOpcode::kSpeculativeNumberDivide
        | IrOpcode::kSpeculativeNumberModulus
        | IrOpcode::kSpeculativeNumberBitwiseAnd
        | IrOpcode::kSpeculativeNumberBitwiseOr
        | IrOpcode::kSpeculativeNumberBitwiseXor
        | IrOpcode::kSpeculativeNumberShiftLeft
        | IrOpcode::kSpeculativeNumberShiftRight
        | IrOpcode::kSpeculativeNumberShiftRightLogical
        | IrOpcode::kSpeculativeAdditiveSafeIntegerAdd
        | IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract => true,
        _ => false,
    }
}

pub unsafe fn HasHeapNumberInputOrOutput(node: *mut Node) -> bool {
    let input_count = Node::InputCount(node);
    for j in 2..input_count {
        let input = Node::InputAt(node, j);
        if Node::opcode(input) == IrOpcode::kNumberConstant {
            let value = *OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(input));
            if !IsSmiDouble(value) {
                return true;
            }
        } else if Node::opcode(input) == IrOpcode::kChangeFloat64HoleToTagged {
            return true;
        } else if Node::opcode(input) == IrOpcode::kLoadField
            && (*FieldAccessOf(Node::op(input))).machine_type.representation() == machine_representation::kFloat64
        {
            return true;
        } else if HasNumberInputsAndOutputs(Node::opcode(input)) {
            return true;
        }
    }
    let range_1 = Node::use_edges(node);
    let mut begin_1 = range_1.begin();
    let end_1 = range_1.end();
    while begin_1.op_ne(end_1) {
        'next: {
            let edge = begin_1.op_deref();
            if !NodeProperties::IsValueEdge(edge) {
                break 'next;
            }
            if HasNumberInputsAndOutputs(Node::opcode(edge.from())) {
                return true;
            }
        }
        Node_UseEdges_iterator::op_inc(&raw mut begin_1);
    }
    false
}

pub unsafe fn CanConsiderForInlining_FeedbackCellRef(
    broker: *mut JSHeapBroker,
    feedback_cell: FeedbackCellRef,
) -> bool {
    let feedback_vector = FeedbackCellRef::feedback_vector(&raw const feedback_cell, broker);
    if !feedback_vector.has_value() {
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 35>(
                        op_shl_StdoutStream_FeedbackCellRef_0(
                            op_shl_i8_array_ref::<StdoutStream, 17>(
                                t_1.live(),
                                c"Cannot consider ".as_ptr() as *const [i8; 17],
                            ),
                            feedback_cell,
                        ),
                        c" for inlining (no feedback vector)".as_ptr() as *const [i8; 35],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        return false;
    }
    let shared = FeedbackVectorRef::shared_function_info(
        OptionalRef_ArrowOperatorHelper::<FeedbackVectorRef>::op_arrow(
            &mut feedback_vector.compiler_op_arrow_const_7e66d(),
        ),
        broker,
    );
    if !SharedFunctionInfoRef::HasBytecodeArray(&raw const shared) {
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t_2, StdoutStream);
                StdoutStream::ctor(t_2.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 28>(
                        op_shl_StdoutStream_f868(
                            op_shl_i8_array_ref::<StdoutStream, 17>(
                                t_2.live(),
                                c"Cannot consider ".as_ptr() as *const [i8; 17],
                            ),
                            shared,
                        ),
                        c" for inlining (no bytecode)".as_ptr() as *const [i8; 28],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        return false;
    }
    // Ensure we have a persistent handle to the bytecode in order to avoid
    // flushing it during the remaining compilation.
    SharedFunctionInfoRef::GetBytecodeArray(&raw const shared, broker);
    // Read feedback vector again in case it got flushed before we were able to
    // prevent flushing above.
    let feedback_vector_again = FeedbackCellRef::feedback_vector(&raw const feedback_cell, broker);
    if !feedback_vector_again.has_value() {
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t_3, StdoutStream);
                StdoutStream::ctor(t_3.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 35>(
                        op_shl_StdoutStream_f868(
                            op_shl_i8_array_ref::<StdoutStream, 17>(
                                t_3.live(),
                                c"Cannot consider ".as_ptr() as *const [i8; 17],
                            ),
                            shared,
                        ),
                        c" for inlining (no feedback vector)".as_ptr() as *const [i8; 35],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        return false;
    }
    if !ObjectRef::equals(
        OptionalRef_ArrowOperatorHelper::<FeedbackVectorRef>::op_arrow(
            &mut feedback_vector_again.compiler_op_arrow_const_7e66d(),
        ) as *const ObjectRef,
        feedback_vector.compiler_op_deref_const_b5237().base.base,
    ) {
        // The new feedback vector likely contains lots of uninitialized slots, so
        // it doesn't make much sense to inline this function now.
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t_4, StdoutStream);
                StdoutStream::ctor(t_4.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 40>(
                        op_shl_StdoutStream_f868(
                            op_shl_i8_array_ref::<StdoutStream, 17>(
                                t_4.live(),
                                c"Not considering ".as_ptr() as *const [i8; 17],
                            ),
                            shared,
                        ),
                        c" for inlining (feedback vector changed)".as_ptr() as *const [i8; 40],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        return false;
    }
    let inlineability = SharedFunctionInfoRef::GetInlineability(&raw const shared, code_kind::TURBOFAN_JS, broker);
    if inlineability != SharedFunctionInfo::kIsInlineable {
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t_5, StdoutStream);
                StdoutStream::ctor(t_5.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_Inlineability_0(
                            op_shl_i8_array_ref::<StdoutStream, 24>(
                                op_shl_StdoutStream_f868(
                                    op_shl_i8_array_ref::<StdoutStream, 17>(
                                        t_5.live(),
                                        c"Cannot consider ".as_ptr() as *const [i8; 17],
                                    ),
                                    shared,
                                ),
                                c" for inlining (reason: ".as_ptr() as *const [i8; 24],
                            ),
                            inlineability,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        return false;
    }
    if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
        {
            rt::temp!(t_6, StdoutStream);
            StdoutStream::ctor(t_6.p());
            ostream::__Cr_op_shl_fn_54236(
                op_shl_StdoutStream_FeedbackVectorRef_0(
                    op_shl_i8_array_ref::<StdoutStream, 20>(
                        op_shl_StdoutStream_f868(
                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                t_6.live(),
                                c"Considering ".as_ptr() as *const [i8; 13],
                            ),
                            shared,
                        ),
                        c" for inlining with ".as_ptr() as *const [i8; 20],
                    ),
                    feedback_vector.compiler_op_deref_const_b5237(),
                ) as *mut ostream,
                Some(endl_i8_char_traits_i8),
            );
        }
    }
    true
}

pub unsafe fn CanConsiderForInlining(broker: *mut JSHeapBroker, function: JSFunctionRef) -> bool {
    let feedback_cell = JSFunctionRef::raw_feedback_cell(&raw const function, broker);
    let result = CanConsiderForInlining_FeedbackCellRef(broker, feedback_cell);
    if result {
        rt::check!(
            ObjectRef::equals(
                &JSFunctionRef::shared(&raw const function, broker).base.base,
                FeedbackCellRef::shared_function_info(&raw const feedback_cell, broker)
                    .compiler_value_const_23901()
                    .base
                    .base
            ),
            V8_Fatal,
            c"function.shared(broker).equals( feedback_cell.shared_function_info(broker).value())"
        );
    }
    result
}

impl JSInliningHeuristic {
    pub unsafe fn CollectFunctions(
        this: *mut Self,
        node: *mut Node,
        functions_size: i32,
    ) -> JSInliningHeuristic_Candidate {
        let callee = Node::InputAt(node, 0);
        let mut out = JSInliningHeuristic_Candidate::new();
        out.node = node;
        let m = HeapObjectMatcher::new(callee);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
            && ObjectRef::IsJSFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
        {
            let function = ObjectRef::AsJSFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base);
            out.functions[0] = OptionalRef::<JSFunctionRef>::new_JSFunctionRef(function);
            if CanConsiderForInlining(Self::broker(this), function) {
                out.bytecode[0] =
                    OptionalRef::<BytecodeArrayRef>::new_BytecodeArrayRef(SharedFunctionInfoRef::GetBytecodeArray(
                        &JSFunctionRef::shared(&raw const function, Self::broker(this)),
                        Self::broker(this),
                    ));
                out.num_functions = 1;
                out.has_heapnumber_params = HasHeapNumberInputOrOutput(node);
                return out;
            }
        }
        if m.base.base.IsPhi() {
            let value_input_count = Operator::ValueInputCount(Node::op(m.base.base.node()));
            if value_input_count > functions_size {
                out.num_functions = 0;
                return out;
            }
            for n in 0..value_input_count {
                let m2 = HeapObjectMatcher::new(Node::InputAt(callee, n));
                if !ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m2.base)
                    || !ObjectRef::IsJSFunction(&HeapObjectMatcher::Ref(&raw const m2, Self::broker(this)).base)
                {
                    out.num_functions = 0;
                    return out;
                }
                *(&raw mut out.functions as *mut OptionalRef<JSFunctionRef>).offset(n as isize) =
                    OptionalRef::<JSFunctionRef>::new_JSFunctionRef(ObjectRef::AsJSFunction(
                        &HeapObjectMatcher::Ref(&raw const m2, Self::broker(this)).base,
                    ));
                let function = (*(&raw mut out.functions as *mut OptionalRef<JSFunctionRef>).offset(n as isize))
                    .compiler_value_const_ac41e();
                if CanConsiderForInlining(Self::broker(this), function) {
                    *(&raw mut out.bytecode as *mut OptionalRef<BytecodeArrayRef>).offset(n as isize) =
                        OptionalRef::<BytecodeArrayRef>::new_BytecodeArrayRef(SharedFunctionInfoRef::GetBytecodeArray(
                            &JSFunctionRef::shared(&raw const function, Self::broker(this)),
                            Self::broker(this),
                        ));
                }
            }
            out.num_functions = value_input_count;
            return out;
        }
        if m.base.base.IsCheckClosure() {
            let feedback_cell = MakeRef_FeedbackCell(Self::broker(this), FeedbackCellOf(m.base.base.op()));
            if CanConsiderForInlining_FeedbackCellRef(Self::broker(this), feedback_cell) {
                out.shared_info = OptionalRef::<SharedFunctionInfoRef>::new_SharedFunctionInfoRef(
                    FeedbackCellRef::shared_function_info(&raw const feedback_cell, Self::broker(this))
                        .compiler_value_const_23901(),
                );
                out.bytecode[0] =
                    OptionalRef::<BytecodeArrayRef>::new_BytecodeArrayRef(SharedFunctionInfoRef::GetBytecodeArray(
                        OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                            &mut out.shared_info.compiler_op_arrow_const_f554e(),
                        ),
                        Self::broker(this),
                    ));
            }
            out.num_functions = 1;
            return out;
        }
        if m.base.base.IsJSCreateClosure() {
            let n = JSCreateClosureNode::new(callee);
            let feedback_cell = JSCreateClosureNode::GetFeedbackCellRefChecked(&raw const n, Self::broker(this));
            if CanConsiderForInlining_FeedbackCellRef(Self::broker(this), feedback_cell) {
                out.shared_info = OptionalRef::<SharedFunctionInfoRef>::new_SharedFunctionInfoRef(
                    FeedbackCellRef::shared_function_info(&raw const feedback_cell, Self::broker(this))
                        .compiler_value_const_23901(),
                );
                out.bytecode[0] =
                    OptionalRef::<BytecodeArrayRef>::new_BytecodeArrayRef(SharedFunctionInfoRef::GetBytecodeArray(
                        OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                            &mut out.shared_info.compiler_op_arrow_const_f554e(),
                        ),
                        Self::broker(this),
                    ));
                rt::check!(
                    ObjectRef::equals(
                        OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                            &mut out.shared_info.compiler_op_arrow_const_f554e()
                        ) as *const ObjectRef,
                        n.shared_info().base.base
                    ),
                    V8_Fatal,
                    c"out.shared_info->equals(n.shared_info())"
                );
            }
            out.num_functions = 1;
            return out;
        }
        out.num_functions = 0;
        out
    }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if Self::mode(this) == Self::kWasmWrappersOnly || Self::mode(this) == Self::kWasmFullInlining {
            if Node::opcode(node) == IrOpcode::kJSWasmCall {
                return JSInliner::ReduceJSWasmCall(&raw mut (*this).inliner_, node);
            }
            return Reducer::NoChange();
        }
        if !IrOpcode::IsInlineeOpcode(Node::opcode(node)) {
            return Reducer::NoChange();
        }
        // Check if we already saw that {node} before, and if so, just skip it.
        if __Cr_op_ne_T_T_76893::<u32, __Cr___tree_node_51565<u32, u32>>(
            set_u32_less_u32_ZoneAllocator_u32::find_u32_ref(&raw mut (*this).seen_.base, &Node::id(node)),
            set_u32_less_u32_ZoneAllocator_u32::__Cr_end_fab3b::<__Cr___tree_node_51565<u32, u32>>(
                &raw mut (*this).seen_.base,
            ),
        ) {
            return Reducer::NoChange();
        }
        // Check if the {node} is an appropriate candidate for inlining.
        let mut candidate = Self::CollectFunctions(this, node, Self::kMaxCallPolymorphism);
        if candidate.num_functions == 0 {
            return Reducer::NoChange();
        }
        let mut can_inline_candidate = false;
        let mut candidate_is_small = true;
        candidate.total_size = 0;
        let frame_state = FrameState::new(NodeProperties::GetFrameStateInput(node));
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
                                .compiler_value_const_ac41e(),
                            Self::broker(this),
                        )
                    } else {
                        candidate.shared_info.compiler_value_const_23901()
                    };
                *(&raw mut candidate.can_inline_function as *mut bool).offset(i as isize) =
                    (*(&raw mut candidate.bytecode as *mut OptionalRef<BytecodeArrayRef>).offset(i as isize))
                        .has_value();
                // Because of concurrent optimization, optimization of the inlining
                // candidate could have been disabled meanwhile.
                // JSInliner will check this again and not actually inline the function in
                // this case.
                rt::check!(!*(&raw mut candidate.can_inline_function as *mut bool).offset(i as isize) || (SharedFunctionInfoRef::IsInlineable(&raw const shared, code_kind::TURBOFAN_JS, Self::broker(this)) || op_eq_Inlineability_3d39(SharedFunctionInfoRef::GetInlineability(&raw const shared, code_kind::TURBOFAN_JS, Self::broker(this)), turboshaft_any_of_2aecf::<SharedFunctionInfo_Inlineability, __tuple_impl_960a>::new_Inlineability_ref(&SharedFunctionInfo::kHasOptimizationDisabled, &SharedFunctionInfo::kMayContainBreakPoints))), V8_Fatal, c"candidate.can_inline_function[i] implies shared.IsInlineable(CodeKind::TURBOFAN_JS, broker()) || shared.GetInlineability(CodeKind::TURBOFAN_JS, broker()) == turboshaft::any_of(SharedFunctionInfo::kHasOptimizationDisabled, SharedFunctionInfo::kMayContainBreakPoints)");
                // Do not allow direct recursion i.e. f() -> f(). We still allow indirect
                // recursion like f() -> g() -> f(). The indirect recursion is helpful in
                // cases where f() is a small dispatch function that calls the appropriate
                // function. In the case of direct recursion, we only have some static
                // information for the first level of inlining and it may not be that useful
                // to just inline one level in recursive calls. In some cases like tail
                // recursion we may benefit from recursive inlining, if we have additional
                // analysis that converts them to iterative implementations. Though it is
                // not obvious if such an analysis is needed.
                if FrameStateInfo::shared_info(frame_info)
                    .internal_ToHandle_T_const_64_1503d(&raw mut frame_shared_info)
                    && {
                        let a_1 = SharedFunctionInfoRef::object(&raw const shared);
                        frame_shared_info.equals(a_1)
                    }
                {
                    if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                        {
                            rt::temp!(t_2, StdoutStream);
                            StdoutStream::ctor(t_2.p());
                            ostream::__Cr_op_shl_fn_54236(
                                op_shl_i8_array_ref::<StdoutStream, 32>(
                                    op_shl_i8_ptr_ref::<StdoutStream>(
                                        op_shl_i8_array_ref::<StdoutStream, 2>(
                                            op_shl_u32_ref::<StdoutStream>(
                                                op_shl_i8_array_ref::<StdoutStream, 28>(
                                                    t_2.live(),
                                                    c"Not considering call site #".as_ptr() as *const [i8; 28],
                                                ),
                                                Node::id(node),
                                            ),
                                            c":".as_ptr() as *const [i8; 2],
                                        ),
                                        Operator::mnemonic(Node::op(node)),
                                    ),
                                    c", because of recursive inlining".as_ptr() as *const [i8; 32],
                                ) as *mut ostream,
                                Some(endl_i8_char_traits_i8),
                            );
                        }
                    }
                    *(&raw mut candidate.can_inline_function as *mut bool).offset(i as isize) = false;
                }
                if *(&raw mut candidate.can_inline_function as *mut bool).offset(i as isize) {
                    can_inline_candidate = true;
                    let bytecode = (*(&raw mut candidate.bytecode as *mut OptionalRef<BytecodeArrayRef>)
                        .offset(i as isize))
                    .compiler_value_const_fe64a();
                    let v_3 = BytecodeArrayRef::length(&raw const bytecode);
                    candidate.total_size = candidate.total_size.wrapping_add(v_3);
                    let v_4 = BytecodeArrayRef::length(&raw const bytecode);
                    candidate.own_size = candidate.own_size.wrapping_add(v_4);
                    let mut inlined_bytecode_size: u32 = 0;
                    let function =
                        *(&raw mut candidate.functions as *mut OptionalRef<JSFunctionRef>).offset(i as isize);
                    if function.to_bool() {
                        let code = JSFunctionRef::code(
                            OptionalRef_ArrowOperatorHelper::<JSFunctionRef>::op_arrow(
                                &mut function.compiler_op_arrow_const_4d239(),
                            ),
                            Self::broker(this),
                        );
                        if code.to_bool() {
                            inlined_bytecode_size =
                                CodeRef::GetInlinedBytecodeSize(OptionalRef_ArrowOperatorHelper::<CodeRef>::op_arrow(
                                    &mut code.compiler_op_arrow_const_9d4ac(),
                                ));
                            candidate.total_size = candidate.total_size.wrapping_add(inlined_bytecode_size as i32);
                        }
                    }
                    let mut this_function_small = false;
                    if IsSmall(BytecodeArrayRef::length(&raw const bytecode).wrapping_add(inlined_bytecode_size as i32))
                    {
                        this_function_small = true;
                    } else if candidate.has_heapnumber_params
                        && IsSmallWithHeapNumberParam(BytecodeArrayRef::length(&raw const bytecode))
                    {
                        this_function_small = true;
                    }
                    candidate_is_small = candidate_is_small && this_function_small;
                }
            }
            i = i.wrapping_add(1);
        }
        if !can_inline_candidate {
            return Reducer::NoChange();
        }
        // Gather feedback on how often this call site has been hit before.
        if Node::opcode(node) == IrOpcode::kJSCall {
            let p = *CallParametersOf(Node::op(node));
            candidate.frequency = *CallParameters::frequency(&raw const p);
        } else {
            let p = *ConstructParametersOf(Node::op(node));
            candidate.frequency = *ConstructParameters::frequency(&raw const p);
        }
        // Don't consider a {candidate} whose frequency is below the
        // threshold, i.e. a call site that is only hit once every N
        // invocations of the caller.
        if candidate.frequency.IsKnown()
            && (candidate.frequency.value() as f64) < (*v8_flags.p()).min_inlining_frequency.to_f64()
        {
            return Reducer::NoChange();
        }
        // Found a candidate. Insert it into the set of seen nodes s.t. we don't
        // revisit in the future. Note this insertion happens here and not earlier in
        // order to make inlining decisions order-independent. A node may not be a
        // candidate when first seen, but later reductions may turn it into a valid
        // candidate. In that case, the node should be revisited by
        // JSInliningHeuristic.
        set_u32_less_u32_ZoneAllocator_u32::__Cr_insert_u32_ref_6eb96(&raw mut (*this).seen_.base, &mut Node::id(node));
        // Forcibly inline small functions here. In the case of polymorphic inlining
        // candidate_is_small is set only when all functions are small.
        if candidate_is_small && (*this).total_ignored_bytecode_size_ < (*this).max_inlined_bytecode_size_small_total_ {
            if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t_5, StdoutStream);
                    StdoutStream::ctor(t_5.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_ptr_ref::<StdoutStream>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_u32_ref::<StdoutStream>(
                                    op_shl_i8_array_ref::<StdoutStream, 42>(
                                        t_5.live(),
                                        c"Inlining small function(s) at call site #".as_ptr() as *const [i8; 42],
                                    ),
                                    Node::id(node),
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            Operator::mnemonic(Node::op(node)),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return Self::InlineCandidate(this, &raw const candidate, true);
        }
        if (*this).total_inlined_bytecode_size_ >= (*this).max_inlined_bytecode_size_absolute_ {
            return Reducer::NoChange();
        }
        // In the general case we remember the candidate for later.
        set_Candidate_04dc::insert_Candidate_ref(&raw mut (*this).candidates_.base, &raw const candidate);
        Reducer::NoChange()
    }

    /// Processes the list of candidates gathered while the reducer was running,
    /// and inlines call sites that the heuristic determines to be important.
    pub unsafe fn Finalize(this: *mut Self) {
        if set_Candidate_04dc::__Cr_empty_const_455a9(&raw const (*this).candidates_.base) {
            // Nothing to do without candidates.
            return;
        }
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            Self::PrintCandidates(this);
        }
        // We inline at most one candidate in every iteration of the fixpoint.
        // This is to ensure that we don't consume the full inlining budget
        // on things that aren't called very often.
        // TODO(bmeurer): Use std::priority_queue instead of std::set here.
        while !set_Candidate_04dc::__Cr_empty_const_455a9(&raw const (*this).candidates_.base) {
            let i = set_Candidate_04dc::__Cr_begin_7a6e7::<
                __Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>,
            >(&raw mut (*this).candidates_.base);
            let candidate = *__tree_const_iterator_Candidate_7836::__Cr_op_deref_const_5e1ef(&raw const i);
            set_Candidate_04dc::erase___tree_const_iterator_Candidate_7836(&raw mut (*this).candidates_.base, i);
            // Ignore this candidate if it's no longer valid.
            if !IrOpcode::IsInlineeOpcode(Node::opcode(candidate.node)) {
                continue;
            }
            if Node::IsDead(candidate.node) {
                continue;
            }
            // We re-check HasHeapNumberInputOrOutput because the inputs/outputs of this
            // function could have previously been function calls that now have been
            // inlined and thusly revealed HeapNumbers.
            if HasHeapNumberInputOrOutput(candidate.node)
                && IsSmallWithHeapNumberParam(candidate.own_size)
                && (*this).total_ignored_bytecode_size_ < (*this).max_inlined_bytecode_size_small_total_
            {
                let reduction = Self::InlineCandidate(this, &raw const candidate, true);
                if reduction.Changed() {
                    return;
                }
            }
            // Make sure we have some extra budget left, so that any small functions
            // exposed by this function would be given a chance to inline.
            let size_of_candidate =
                candidate.total_size as f64 * (*v8_flags.p()).reserve_inline_budget_scale_factor.to_f64();
            let total_size = (*this).total_inlined_bytecode_size_.wrapping_add(rt::f64_to_i32(size_of_candidate));
            if total_size > (*this).max_inlined_bytecode_size_cumulative_ {
                OptimizedCompilationInfo::set_could_not_inline_all_candidates((*this).info_);
                // Try if any smaller functions are available to inline.
                continue;
            }
            let reduction = Self::InlineCandidate(this, &raw const candidate, false);
            if reduction.Changed() {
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

pub unsafe fn CollectStateValuesOwnedUses(
    node: *mut Node,
    state_values: *mut Node,
    uses_buffer: *mut NodeAndIndex,
    use_count: *mut usize,
    max_uses: usize,
) -> bool {
    if Node::opcode(state_values) == IrOpcode::kDeadValue {
        return false;
    }
    // Only accumulate states that are not shared with other users.
    if Node::UseCount(state_values) > 1 {
        return true;
    }
    let mut i: i32 = 0;
    while i < Node::InputCount(state_values) {
        let input = Node::InputAt(state_values, i);
        if Node::opcode(input) == IrOpcode::kStateValues {
            if !CollectStateValuesOwnedUses(node, input, uses_buffer, use_count, max_uses) {
                return false;
            }
        } else if input == node {
            if *use_count >= max_uses {
                return false;
            }
            *uses_buffer.add(*use_count) = NodeAndIndex { node: state_values, index: i };
            *use_count = (*use_count).wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    true
}

impl JSInliningHeuristic {
    pub unsafe fn DuplicateStateValuesAndRename(
        this: *mut Self,
        state_values: *mut Node,
        from: *mut Node,
        to: *mut Node,
        mode: JSInliningHeuristic_StateCloneMode,
    ) -> *mut Node {
        // Only rename in states that are not shared with other users. This needs to
        // be in sync with the condition in {CollectStateValuesOwnedUses}.
        let mut copy: *mut Node = if mode == Self::kChangeInPlace && Node::UseCount(state_values) <= 1 {
            state_values
        } else {
            std::ptr::null_mut::<Node>()
        };
        let mut i: i32 = 0;
        while i < Node::InputCount(state_values) {
            let input = Node::InputAt(state_values, i);
            let processed: *mut Node = if Node::opcode(input) == IrOpcode::kStateValues {
                Self::DuplicateStateValuesAndRename(this, input, from, to, mode)
            } else if input == from {
                to
            } else {
                input
            };
            if processed != input {
                if copy.is_null() {
                    copy = TFGraph::CloneNode(Self::graph(this), state_values);
                }
                Node::ReplaceInput(copy, i, processed);
            }
            i = i.wrapping_add(1);
        }
        if !copy.is_null() { copy } else { state_values }
    }
}

pub unsafe fn CollectFrameStateUniqueUses(
    node: *mut Node,
    frame_state: FrameState,
    uses_buffer: *mut NodeAndIndex,
    use_count: *mut usize,
    max_uses: usize,
) -> bool {
    // Only accumulate states that are not shared with other users.
    if Node::UseCount(frame_state.base.base.op_arrow()) > 1 {
        return true;
    }
    if frame_state.stack() == node {
        if *use_count >= max_uses {
            return false;
        }
        *uses_buffer.add(*use_count) =
            NodeAndIndex { node: frame_state.base.base.to_Node_ptr(), index: FrameState::kFrameStateStackInput };
        *use_count = (*use_count).wrapping_add(1);
    }
    if !CollectStateValuesOwnedUses(node, frame_state.locals(), uses_buffer, use_count, max_uses) {
        return false;
    }
    true
}

impl JSInliningHeuristic {
    pub unsafe fn DuplicateFrameStateAndRename(
        this: *mut Self,
        frame_state: FrameState,
        from: *mut Node,
        to: *mut Node,
        mode: JSInliningHeuristic_StateCloneMode,
    ) -> FrameState {
        // Only rename in states that are not shared with other users. This needs to
        // be in sync with the condition in {DuplicateFrameStateAndRename}.
        if Node::UseCount(frame_state.base.base.op_arrow()) > 1 {
            return frame_state;
        }
        let mut copy: *mut Node = if mode == Self::kChangeInPlace {
            frame_state.base.base.to_Node_ptr()
        } else {
            std::ptr::null_mut::<Node>()
        };
        if frame_state.stack() == from {
            if copy.is_null() {
                copy = TFGraph::CloneNode(Self::graph(this), frame_state.base.base.to_Node_ptr());
            }
            Node::ReplaceInput(copy, FrameState::kFrameStateStackInput, to);
        }
        let locals = frame_state.locals();
        let new_locals = Self::DuplicateStateValuesAndRename(this, locals, from, to, mode);
        if new_locals != locals {
            if copy.is_null() {
                copy = TFGraph::CloneNode(Self::graph(this), frame_state.base.base.to_Node_ptr());
            }
            Node::ReplaceInput(copy, FrameState::kFrameStateLocalsInput, new_locals);
        }
        if !copy.is_null() { FrameState::new(copy) } else { frame_state }
    }

    pub unsafe fn TryReuseDispatch(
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
        //  Phi(callee)      EffectPhi(effect_phi) |
        //     ^                    ^              |
        //     |                    |              |
        //     +----+               |              |
        //     |    |               |              |
        //     |   StateValues      |              |
        //     |       ^            |              |
        //     +----+  |            |              |
        //     |    |  |            |              |
        //     |    FrameState      |              |
        //     |           ^        |              |
        //     |           |        |          +---+
        //     |           |        |          |   |
        //     +----+     Checkpoint(checkpoint)   |
        //     |    |           ^                  |
        //     |    StateValues |    +-------------+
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
        //     |   StateValues  |    |  |   StateValues       |
        //     |       ^        |    |  |       ^             |
        //     +----+  |        |    |  +----+  |             |
        //     |    |  |        |    |  |    |  |             |
        //     |    FrameState  |    |  |    FrameState       |
        //     |           ^    |    |  |           ^         |
        //     |           |    |    |  |           |         |
        //     |           |    |    |  |           |         |
        //     +----+     Checkpoint |  +----+     Checkpoint |
        //     |    |           ^    |  |    |           ^    |
        //     |    StateValues |    |  |    StateValues |    |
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
        //                             EffectPhi
        //                             Phi
        //                              |
        //                             ...

        // Bailout if the call is not polymorphic anymore (other reducers might
        // have replaced the callee phi with a constant).
        if Node::opcode(callee) != IrOpcode::kPhi {
            return false;
        }
        // If there is a control node between the callee computation
        // and the call, bail out.
        let merge = NodeProperties::GetControlInput(callee, 0);
        if NodeProperties::GetControlInput(node, 0) != merge {
            return false;
        }
        // If there is a non-checkpoint effect node between the callee computation
        // and the call, bail out. We will drop any checkpoint between the call and
        // the callee phi because the callee computation should have its own
        // checkpoint that the call can fall back to.
        let mut checkpoint: *mut Node = std::ptr::null_mut::<Node>();
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        if Node::opcode(effect) == IrOpcode::kCheckpoint {
            checkpoint = effect;
            if NodeProperties::GetControlInput(checkpoint, 0) != merge {
                return false;
            }
            effect = NodeProperties::GetEffectInput(effect, 0);
        }
        if Node::opcode(effect) != IrOpcode::kEffectPhi {
            return false;
        }
        if NodeProperties::GetControlInput(effect, 0) != merge {
            return false;
        }
        let effect_phi = effect;
        // The effect phi, the callee, the call and the checkpoint must be the only
        // users of the merge.
        let range_1 = Node::uses(merge);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let merge_use = begin_1.op_deref();
            if merge_use != effect_phi && merge_use != callee && merge_use != node && merge_use != checkpoint {
                return false;
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        // The effect phi must be only used by the checkpoint or the call.
        let range_2 = Node::uses(effect_phi);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.op_ne(end_2) {
            let effect_phi_use = begin_2.op_deref();
            if effect_phi_use != node && effect_phi_use != checkpoint {
                return false;
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_2);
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
        let kMaxUses: usize = 8;
        rt::local!(replaceable_uses, [NodeAndIndex; 8]);
        let mut replaceable_uses_count: usize = 0;
        // Collect the uses to check case 2.
        let mut checkpoint_state: *mut Node = std::ptr::null_mut::<Node>();
        if !checkpoint.is_null() {
            checkpoint_state = NodeProperties::GetFrameStateInput(checkpoint);
            // {checkpoint} may still be on the GraphReducer stack while its FrameState
            // input has already been replaced with DeadValue by DeadCodeElimination.
            if Node::opcode(checkpoint_state) != IrOpcode::kFrameState {
                return false;
            }
            if !CollectFrameStateUniqueUses(
                callee,
                FrameState::new(checkpoint_state),
                replaceable_uses as *mut NodeAndIndex,
                &raw mut replaceable_uses_count,
                kMaxUses,
            ) {
                return false;
            }
        }
        // Collect the uses to check case 3.
        let frame_state = FrameState::new(NodeProperties::GetFrameStateInput(node));
        if !CollectFrameStateUniqueUses(
            callee,
            frame_state,
            replaceable_uses as *mut NodeAndIndex,
            &raw mut replaceable_uses_count,
            kMaxUses,
        ) {
            return false;
        }
        // Bail out if there is a use of {callee} that is not reachable from 1, 2
        // and 3.
        let range_3 = Node::use_edges(callee);
        let mut begin_3 = range_3.begin();
        let end_3 = range_3.end();
        while begin_3.op_ne(end_3) {
            'next: {
                let edge = begin_3.op_deref();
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
            Node_UseEdges_iterator::op_inc(&raw mut begin_3);
        }
        *num_calls = Operator::ValueInputCount(Node::op(callee));
        // Clone the call and the framestate, including the uniquely reachable
        // state values, making sure that we replace the phi with the constant.
        let mut i: i32 = 0;
        while i < *num_calls {
            // Clone the calls for each branch.
            // We need to specialize the calls to the correct target, effect, and
            // control. We also need to duplicate the checkpoint and the lazy
            // frame state, and change all the uses of the callee to the constant
            // callee.
            let target = Node::InputAt(callee, i);
            let mut effect_phi_effect = Node::InputAt(effect_phi, i);
            let control = Node::InputAt(merge, i);
            if !checkpoint.is_null() {
                // Duplicate the checkpoint.
                let new_checkpoint_state = Self::DuplicateFrameStateAndRename(
                    this,
                    FrameState::new(checkpoint_state),
                    callee,
                    target,
                    if i == (*num_calls).wrapping_sub(1) { Self::kChangeInPlace } else { Self::kCloneState },
                );
                effect_phi_effect = TFGraph::NewNode_FrameState_Node_ptr_Node_ptr(
                    Self::graph(this),
                    Node::op(checkpoint),
                    new_checkpoint_state,
                    effect_phi_effect,
                    control,
                );
            }
            // Duplicate the call.
            let new_lazy_frame_state = Self::DuplicateFrameStateAndRename(
                this,
                frame_state,
                callee,
                target,
                if i == (*num_calls).wrapping_sub(1) { Self::kChangeInPlace } else { Self::kCloneState },
            );
            *inputs.add(0) = target;
            *inputs.offset(input_count.wrapping_sub(3) as isize) = new_lazy_frame_state.base.base.to_Node_ptr();
            *inputs.offset(input_count.wrapping_sub(2) as isize) = effect_phi_effect;
            *inputs.offset(input_count.wrapping_sub(1) as isize) = control;
            let p_1 = if_successes.offset(i as isize);
            *p_1 = TFGraph::NewNode_i32(Self::graph(this), Node::op(node), input_count, inputs, false);
            *calls.offset(i as isize) = *p_1;
            i = i.wrapping_add(1);
        }
        // Mark the control inputs dead, so that we can kill the merge.
        Node::ReplaceInput(
            node,
            input_count.wrapping_sub(1),
            MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph),
        );
        Node::ReplaceInput(callee, *num_calls, MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph));
        Node::ReplaceInput(effect_phi, *num_calls, MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph));
        if !checkpoint.is_null() {
            Node::ReplaceInput(checkpoint, 2, MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph));
        }
        Node::Kill(merge);
        true
    }

    pub unsafe fn CreateOrReuseDispatch(
        this: *mut Self,
        node: *mut Node,
        callee: *mut Node,
        candidate: *const JSInliningHeuristic_Candidate,
        if_successes: *mut *mut Node,
        calls: *mut *mut Node,
        inputs: *mut *mut Node,
        input_count: i32,
        num_calls: *mut i32,
    ) {
        let _position = rt::scoped(SourcePositionTable_Scope::new(
            (*this).source_positions_,
            SourcePositionTable::GetSourcePosition_Node_ptr((*this).source_positions_, node),
        ));
        if Self::TryReuseDispatch(this, node, callee, if_successes, calls, inputs, input_count, num_calls) {
            return;
        }
        let mut fallthrough_control = NodeProperties::GetControlInput(node, 0);
        *num_calls = (*candidate).num_functions;
        // Create the appropriate control flow to dispatch to the cloned calls.
        let mut i: i32 = 0;
        while i < *num_calls {
            // TODO(2206): Make comparison be based on underlying SharedFunctionInfo
            // instead of the target JSFunction reference directly.
            let target = JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                (*(&raw const (*candidate).functions as *const OptionalRef<JSFunctionRef>).offset(i as isize))
                    .compiler_value_const_ac41e()
                    .base
                    .base
                    .base
                    .base,
                Self::broker(this),
            );
            if i != (*num_calls).wrapping_sub(1) {
                let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                    callee,
                    target,
                );
                let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Branch(
                        Self::common(this),
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    check,
                    fallthrough_control,
                );
                fallthrough_control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfFalse(Self::common(this)),
                    branch,
                );
                *if_successes.offset(i as isize) = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfTrue(Self::common(this)),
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
            if Node::opcode(node) == IrOpcode::kJSConstruct {
                // TODO(jgruber, v8:10675): This branch seems unreachable.
                if *inputs.offset(JSConstructNodeBase::<1004>::TargetIndex() as isize)
                    == *inputs.offset(JSConstructNodeBase::<1004>::NewTargetIndex() as isize)
                {
                    *inputs.offset(JSConstructNodeBase::<1004>::NewTargetIndex() as isize) = target;
                }
            }
            *inputs.offset(JSCallOrConstructNode::TargetIndex() as isize) = target;
            *inputs.offset(input_count.wrapping_sub(1) as isize) = *if_successes.offset(i as isize);
            let p_1 = if_successes.offset(i as isize);
            *p_1 = TFGraph::NewNode_i32(Self::graph(this), Node::op(node), input_count, inputs, false);
            *calls.offset(i as isize) = *p_1;
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn InlineCandidate(
        this: *mut Self,
        candidate: *const JSInliningHeuristic_Candidate,
        small_function: bool,
    ) -> Reduction {
        let mut num_calls = (*candidate).num_functions;
        let node = (*candidate).node;
        if num_calls == 1 {
            let reduction = JSInliner::ReduceJSCall(&raw mut (*this).inliner_, node);
            if reduction.Changed() {
                if small_function {
                    let v_1 = BytecodeArrayRef::length(&(*candidate).bytecode[0].compiler_value_const_fe64a());
                    (*this).total_ignored_bytecode_size_ = (*this).total_ignored_bytecode_size_.wrapping_add(v_1);
                } else {
                    let v_2 = BytecodeArrayRef::length(&(*candidate).bytecode[0].compiler_value_const_fe64a());
                    (*this).total_inlined_bytecode_size_ = (*this).total_inlined_bytecode_size_.wrapping_add(v_2);
                }
            }
            return reduction;
        }
        // Expand the JSCall/JSConstruct node to a subgraph first if
        // we have multiple known target functions.
        rt::local!(calls, [*mut Node; (Self::kMaxCallPolymorphism + 1) as usize]);
        let mut if_successes = rt::room!([*mut Node; Self::kMaxCallPolymorphism as usize]);
        let callee = NodeProperties::GetValueInput(node, 0);
        // Re-collect functions from the live node to check for mutations. This
        // should be rare, but can still happen if the callee has been mutated
        // in-place following another inlining.
        let mut current_candidate = Self::CollectFunctions(this, node, Self::kMaxCallPolymorphism);
        if current_candidate.num_functions != (*candidate).num_functions {
            // Transitioned from Phi to non-phi or vice versa, or a phi changed input
            // count.
            // TODO(dmercadier): transitioning from Phi to non-phi is actually
            // something for which we should probably still inline.. Maybe we could
            // re-queue the candidate or something like that.
            return Reducer::NoChange();
        }
        for i in 0..(*candidate).num_functions {
            if !op_eq_T::<JSFunctionRef>(
                *(&raw mut current_candidate.functions as *mut OptionalRef<JSFunctionRef>).offset(i as isize),
                *(&raw const (*candidate).functions as *const OptionalRef<JSFunctionRef>).offset(i as isize),
            ) {
                // A phi input changed.
                return Reducer::NoChange();
            }
        }
        // Setup the inputs for the cloned call nodes.
        let input_count = Node::InputCount(node);
        let inputs = Zone::AllocateArray::<*mut Node>(TFGraph::zone(Self::graph(this)), input_count as usize);
        for i in 0..input_count {
            *inputs.offset(i as isize) = Node::InputAt(node, i);
        }
        // Create the appropriate control flow to dispatch to the cloned calls.
        Self::CreateOrReuseDispatch(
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
        if NodeProperties::IsExceptionalCall(node, &raw mut if_exception) {
            rt::local!(if_exceptions, [*mut Node; (Self::kMaxCallPolymorphism + 1) as usize]);
            let mut i: i32 = 0;
            while i < num_calls {
                *(&raw mut if_successes as *mut *mut Node).offset(i as isize) =
                    TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfSuccess(Self::common(this)),
                        *(calls as *mut *mut Node).offset(i as isize),
                    );
                *(if_exceptions as *mut *mut Node).offset(i as isize) = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::IfException(Self::common(this)),
                    *(calls as *mut *mut Node).offset(i as isize),
                    *(calls as *mut *mut Node).offset(i as isize),
                );
                i = i.wrapping_add(1);
            }
            // Morph the {if_exception} projection into a join.
            let exception_control = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), num_calls),
                num_calls,
                if_exceptions as *const *mut Node,
                false,
            );
            *(if_exceptions as *mut *mut Node).offset(num_calls as isize) = exception_control;
            let exception_effect = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), num_calls),
                num_calls.wrapping_add(1),
                if_exceptions as *const *mut Node,
                false,
            );
            let exception_value = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, num_calls),
                num_calls.wrapping_add(1),
                if_exceptions as *const *mut Node,
                false,
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                if_exception,
                exception_value,
                exception_effect,
                exception_control,
            );
        }
        // Morph the original call site into a join of the dispatched call sites.
        let control = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), num_calls),
            num_calls,
            &raw mut if_successes as *const *mut Node,
            false,
        );
        *(calls as *mut *mut Node).offset(num_calls as isize) = control;
        let effect = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), num_calls),
            num_calls.wrapping_add(1),
            calls as *const *mut Node,
            false,
        );
        let value = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, num_calls),
            num_calls.wrapping_add(1),
            calls as *const *mut Node,
            false,
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
        // Inline the individual, cloned call sites.
        let mut i: i32 = 0;
        while i < num_calls && (*this).total_inlined_bytecode_size_ < (*this).max_inlined_bytecode_size_absolute_ {
            if *(&raw const (*candidate).can_inline_function as *const bool).offset(i as isize)
                && (small_function
                    || (*this).total_inlined_bytecode_size_ < (*this).max_inlined_bytecode_size_cumulative_)
            {
                let call = *(calls as *mut *mut Node).offset(i as isize);
                let reduction = JSInliner::ReduceJSCall(&raw mut (*this).inliner_, call);
                if reduction.Changed() {
                    if small_function {
                        let v_3 = BytecodeArrayRef::length(
                            &(*(&raw const (*candidate).bytecode as *const OptionalRef<BytecodeArrayRef>)
                                .offset(i as isize))
                            .compiler_value_const_fe64a(),
                        );
                        (*this).total_ignored_bytecode_size_ = (*this).total_ignored_bytecode_size_.wrapping_add(v_3);
                    } else {
                        let v_4 =
                            BytecodeArrayRef::length(OptionalRef_ArrowOperatorHelper::<BytecodeArrayRef>::op_arrow(
                                &mut (*(&raw const (*candidate).bytecode as *const OptionalRef<BytecodeArrayRef>)
                                    .offset(i as isize))
                                .compiler_op_arrow_const_2886b(),
                            ));
                        (*this).total_inlined_bytecode_size_ = (*this).total_inlined_bytecode_size_.wrapping_add(v_4);
                    }
                    // Killing the call node is not strictly necessary, but it is safer to
                    // make sure we do not resurrect the node.
                    Node::Kill(call);
                }
            }
            i = i.wrapping_add(1);
        }
        AdvancedReducer::Replace(value)
    }
}

impl JSInliningHeuristic_CandidateCompare {
    pub unsafe fn call(
        this: *const Self,
        left: *const JSInliningHeuristic_Candidate,
        right: *const JSInliningHeuristic_Candidate,
    ) -> bool {
        let kInlineLeftFirst = true;
        let kInlineRightFirst = false;
        if (*right).frequency.IsUnknown() {
            if (*left).frequency.IsUnknown() {
                // If left and right are both unknown then the ordering is indeterminate,
                // which breaks strict weak ordering requirements, so we fall back to the
                // node id as a tie breaker.
                if (*left).total_size < (*right).total_size {
                    return kInlineLeftFirst;
                } else if (*left).total_size > (*right).total_size {
                    return kInlineRightFirst;
                } else {
                    return Node::id((*left).node) > Node::id((*right).node);
                }
            } else {
                return kInlineLeftFirst;
            }
        } else if (*left).frequency.IsUnknown() {
            return kInlineRightFirst;
        }
        let left_score = (*left).frequency.value() / (*left).total_size as f32;
        let right_score = (*right).frequency.value() / (*right).total_size as f32;
        if left_score > right_score {
            kInlineLeftFirst
        } else if left_score < right_score {
            kInlineRightFirst
        } else {
            Node::id((*left).node) > Node::id((*right).node)
        }
    }
}

impl JSInliningHeuristic {
    /// Dumps candidates to console.
    pub unsafe fn PrintCandidates(this: *mut Self) {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"Budget used: ".as_ptr()),
                                    (*this).total_inlined_bytecode_size_,
                                ),
                                c"/".as_ptr(),
                            ),
                            (*this).max_inlined_bytecode_size_cumulative_,
                        ),
                        c" -- ".as_ptr(),
                    ),
                    set_Candidate_04dc::__Cr_size_const_bb77d(&raw const (*this).candidates_.base),
                ),
                c" candidate(s) for inlining:".as_ptr(),
            ),
            Some(endl_i8_char_traits_i8),
        );
        let mut begin_1 = set_Candidate_04dc::__Cr_begin_7a6e7::<
            __Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>,
        >(&raw mut (*this).candidates_.base);
        let end_1 = set_Candidate_04dc::__Cr_end_fab3b::<
            __Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>,
        >(&raw mut (*this).candidates_.base);
        while __Cr_op_ne_T_T_76893::<
            JSInliningHeuristic_Candidate,
            __Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>,
        >(begin_1, end_1)
        {
            let candidate = __tree_const_iterator_Candidate_7836::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_bool(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_CallFrequency_ref(
                                            op_shl_char_traits_i8_i8_ptr(
                                                ostream::op_shl_u32(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                os as *mut ostream,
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
                Some(endl_i8_char_traits_i8),
            );
            let mut i: i32 = 0;
            while i < (*candidate).num_functions {
                let shared: SharedFunctionInfoRef =
                    if (*(&raw const (*candidate).functions as *const OptionalRef<JSFunctionRef>).offset(i as isize))
                        .has_value()
                    {
                        JSFunctionRef::shared(
                            OptionalRef_ArrowOperatorHelper::<JSFunctionRef>::op_arrow(
                                &mut (*(&raw const (*candidate).functions as *const OptionalRef<JSFunctionRef>)
                                    .offset(i as isize))
                                .compiler_op_arrow_const_4d239(),
                            ),
                            Self::broker(this),
                        )
                    } else {
                        (*candidate).shared_info.compiler_value_const_23901()
                    };
                op_shl(op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"  - target: ".as_ptr()), shared.base.base);
                if (*(&raw const (*candidate).bytecode as *const OptionalRef<BytecodeArrayRef>).offset(i as isize))
                    .has_value()
                {
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c", bytecode size: ".as_ptr()),
                        BytecodeArrayRef::length(OptionalRef_ArrowOperatorHelper::<BytecodeArrayRef>::op_arrow(
                            &mut (*(&raw const (*candidate).bytecode as *const OptionalRef<BytecodeArrayRef>)
                                .offset(i as isize))
                            .compiler_op_arrow_const_2886b(),
                        )),
                    );
                    let function =
                        *(&raw const (*candidate).functions as *const OptionalRef<JSFunctionRef>).offset(i as isize);
                    if function.to_bool() {
                        let code = JSFunctionRef::code(
                            OptionalRef_ArrowOperatorHelper::<JSFunctionRef>::op_arrow(
                                &mut function.compiler_op_arrow_const_4d239(),
                            ),
                            Self::broker(this),
                        );
                        if code.to_bool() {
                            let inlined_bytecode_size =
                                CodeRef::GetInlinedBytecodeSize(OptionalRef_ArrowOperatorHelper::<CodeRef>::op_arrow(
                                    &mut code.compiler_op_arrow_const_9d4ac(),
                                ));
                            if inlined_bytecode_size > 0 {
                                ostream::op_shl_u32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        os as *mut ostream,
                                        c", existing opt code's inlined bytecode size: ".as_ptr(),
                                    ),
                                    inlined_bytecode_size,
                                );
                            }
                        }
                    }
                } else {
                    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c", no bytecode".as_ptr());
                }
                ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(endl_i8_char_traits_i8));
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Candidate_7836::op_inc(&raw mut begin_1);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliningHeuristic {
    pub base: AdvancedReducer,
    pub inliner_: JSInliner,
    pub candidates_: ZoneSet_Candidate_CandidateCompare,
    pub seen_: ZoneSet_u32,
    pub source_positions_: *mut SourcePositionTable,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    pub info_: *mut OptimizedCompilationInfo,
    pub total_inlined_bytecode_size_: i32,
    pub total_ignored_bytecode_size_: i32,
    pub mode_: JSInliningHeuristic_Mode,
    pub max_inlined_bytecode_size_cumulative_: i32,
    pub max_inlined_bytecode_size_absolute_: i32,
    pub max_inlined_bytecode_size_small_total_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliningHeuristic_vtable {
    pub destroy: unsafe fn(*mut JSInliningHeuristic),
    pub delete: unsafe fn(*mut JSInliningHeuristic),
    pub reducer_name: unsafe fn(*const JSInliningHeuristic) -> *const i8,
    pub Finalize: unsafe fn(*mut JSInliningHeuristic),
    pub Reduce: unsafe fn(*mut JSInliningHeuristic, *mut Node) -> Reduction,
}

impl rt::Destroy for JSInliningHeuristic {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSInliningHeuristic) { JSInliningHeuristic::dtor(this) }
}

pub static JSInliningHeuristic_VTABLE: rt::Const<(rt::VTable<JSInliningHeuristic_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSInliningHeuristic_vtable {
            destroy: JSInliningHeuristic::dtor,
            delete: |p0| unsafe {
                JSInliningHeuristic::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: JSInliningHeuristic::reducer_name,
            Finalize: JSInliningHeuristic::Finalize,
            Reduce: JSInliningHeuristic::Reduce,
        },
    },));

impl JSInliningHeuristic {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneSet_u32::internal_dtor_76297(&raw mut (*this).seen_);
        ZoneSet_Candidate_CandidateCompare::internal_dtor_bd1c5(&raw mut (*this).candidates_);
        JSInliner::dtor(&raw mut (*this).inliner_);
        AdvancedReducer::dtor(this as *mut AdvancedReducer);
    }
}

pub type JSInliningHeuristic_Mode = u32;
impl JSInliningHeuristic {
    /// Inline JS calls only.
    pub const kJSOnly: JSInliningHeuristic_Mode = 0;
    /// Inline wasm wrappers only.
    pub const kWasmWrappersOnly: JSInliningHeuristic_Mode = 1;
    /// Inline wasm wrappers and (if supported) whole wasm
    /// functions.
    pub const kWasmFullInlining: JSInliningHeuristic_Mode = 2;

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
        mode: JSInliningHeuristic_Mode,
        wasm_native_module: *const NativeModule,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const JSInliningHeuristic_VTABLE.0.0.slots as *const rt::Table;
        JSInliner::ctor(
            &raw mut (*this).inliner_,
            editor,
            local_zone,
            info,
            jsgraph,
            broker,
            source_positions,
            node_origins,
            wasm_native_module,
            mode == Self::kWasmFullInlining,
        );
        ZoneSet_Candidate_CandidateCompare::ctor(&raw mut (*this).candidates_, local_zone);
        ZoneSet_u32::ctor(&raw mut (*this).seen_, local_zone);
        (*this).source_positions_ = source_positions;
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
        (*this).info_ = info;
        (*this).total_inlined_bytecode_size_ = 0;
        (*this).total_ignored_bytecode_size_ = 0;
        (*this).mode_ = mode;
        (*this).max_inlined_bytecode_size_cumulative_ = (*v8_flags.p()).max_inlined_bytecode_size_cumulative.to_i32();
        (*this).max_inlined_bytecode_size_absolute_ = (*v8_flags.p()).max_inlined_bytecode_size_absolute.to_i32();
        (*this).max_inlined_bytecode_size_small_total_ = (*v8_flags.p()).max_inlined_bytecode_size_small_total.to_i32();
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSInliningHeuristic".as_ptr() }

    #[inline]
    pub unsafe fn total_inlined_bytecode_size(this: *const Self) -> i32 {
        (*this).total_inlined_bytecode_size_.wrapping_add((*this).total_ignored_bytecode_size_)
    }

    /// This limit currently matches what the old compiler did. We may want to
    /// re-evaluate and come up with a proper limit for TurboFan.
    pub const kMaxCallPolymorphism: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliningHeuristic_Candidate {
    pub functions: [OptionalRef<JSFunctionRef>; JSInliningHeuristic::kMaxCallPolymorphism as usize],
    /// In the case of polymorphic inlining, this tells if each of the
    /// functions could be inlined.
    pub can_inline_function: [bool; JSInliningHeuristic::kMaxCallPolymorphism as usize],
    /// Strong references to bytecode to ensure it is not flushed from SFI
    /// while choosing inlining candidates.
    pub bytecode: [OptionalRef<BytecodeArrayRef>; JSInliningHeuristic::kMaxCallPolymorphism as usize],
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

impl JSInliningHeuristic_Candidate {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            functions: {
                let mut v_1 = rt::room!([OptionalRef<JSFunctionRef>; 4]);
                rt::construct_array(&raw mut v_1 as *mut OptionalRef<JSFunctionRef>, rt::len(&raw const v_1), |e_2| {
                    *e_2 = OptionalRef::<JSFunctionRef>::new()
                });
                v_1
            },
            can_inline_function: [false; JSInliningHeuristic::kMaxCallPolymorphism as usize],
            bytecode: {
                let mut v_3 = rt::room!([OptionalRef<BytecodeArrayRef>; 4]);
                rt::construct_array(
                    &raw mut v_3 as *mut OptionalRef<BytecodeArrayRef>,
                    rt::len(&raw const v_3),
                    |e_4| *e_4 = OptionalRef::<BytecodeArrayRef>::new(),
                );
                v_3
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

/// Comparator for candidates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInliningHeuristic_CandidateCompare {
    pub _empty: u8,
}

pub type JSInliningHeuristic_StateCloneMode = u32;
impl JSInliningHeuristic {
    pub const kCloneState: JSInliningHeuristic_StateCloneMode = 0;
    pub const kChangeInPlace: JSInliningHeuristic_StateCloneMode = 1;

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    /// TODO(neis): Make heap broker a component of JSGraph?
    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }

    #[inline]
    pub unsafe fn mode(this: *const Self) -> JSInliningHeuristic_Mode { (*this).mode_ }
}
