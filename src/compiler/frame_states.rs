// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/frame-states.cc, src/compiler/frame-states.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__vector::vector::__Cr_vector_Node_ptr_6063a;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::hashing::hash_value_usize;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::common::globals::kInvalidDispatchHandle_;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, FrameState, SparseInputMask};
use crate::src::compiler::heap_refs::SharedFunctionInfoRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::hashing::hash_combine_i32_ae29;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::objects::Brief;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::utils::{BytecodeOffset, op_shl_BytecodeOffset};
use crate::src::wasm::value_type::CanonicalSig;

pub unsafe fn hash_value_OutputFrameStateCombine_ref(sc: *const OutputFrameStateCombine) -> usize {
    hash_value_usize((*sc).parameter_)
}

pub unsafe fn op_shl_OutputFrameStateCombine_ref(os: *mut ostream, sc: *const OutputFrameStateCombine) -> *mut ostream {
    if (*sc).parameter_ == OutputFrameStateCombine::kInvalidIndex {
        return op_shl_char_traits_i8_i8_ptr(os, c"Ignore".as_ptr());
    }
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"PokeAt(".as_ptr()), (*sc).parameter_),
        c")".as_ptr(),
    )
}

pub unsafe fn op_eq_FrameStateFunctionInfo_ref(
    lhs: *const FrameStateFunctionInfo,
    rhs: *const FrameStateFunctionInfo,
) -> bool {
    // If these static_asserts fail, then you've probably added a new field to
    // FrameStateFunctionInfo or JSToWasmFrameStateFunctionInfo. Make sure to
    // take it into account in this function, and update the static_assert.

    const { assert!(size_of::<FrameStateFunctionInfo>() == 40) };
    const { assert!(size_of::<JSToWasmFrameStateFunctionInfo>() == 48) };
    if FrameStateFunctionInfo::wasm_liftoff_frame_size(lhs) != FrameStateFunctionInfo::wasm_liftoff_frame_size(rhs)
        || FrameStateFunctionInfo::wasm_function_index(lhs) != FrameStateFunctionInfo::wasm_function_index(rhs)
    {
        return false;
    }
    // JSToWasmFrameStateFunctionInfo has an additional signature_ field.
    // Two frame states with different wasm signatures must not compare equal,
    // otherwise CSE/GVN can merge them and the deoptimizer will use the wrong
    // signature to materialize the continuation frame.
    if FrameStateFunctionInfo::type_(lhs) == frame_state_type::kJSToWasmBuiltinContinuation
        && FrameStateFunctionInfo::type_(rhs) == frame_state_type::kJSToWasmBuiltinContinuation
    {
        if JSToWasmFrameStateFunctionInfo::signature(lhs as *const JSToWasmFrameStateFunctionInfo)
            != JSToWasmFrameStateFunctionInfo::signature(rhs as *const JSToWasmFrameStateFunctionInfo)
        {
            return false;
        }
    }
    FrameStateFunctionInfo::type_(lhs) == FrameStateFunctionInfo::type_(rhs)
        && FrameStateFunctionInfo::parameter_count(lhs) == FrameStateFunctionInfo::parameter_count(rhs)
        && FrameStateFunctionInfo::max_arguments(lhs) == FrameStateFunctionInfo::max_arguments(rhs)
        && FrameStateFunctionInfo::local_count(lhs) == FrameStateFunctionInfo::local_count(rhs)
        && FrameStateFunctionInfo::shared_info(lhs).equals(FrameStateFunctionInfo::shared_info(rhs))
        && FrameStateFunctionInfo::bytecode_array(lhs).equals(FrameStateFunctionInfo::bytecode_array(rhs))
}

pub unsafe fn op_eq(lhs: *const FrameStateInfo, rhs: *const FrameStateInfo) -> bool {
    // If this static_assert fails, then you've probably added a new field to
    // FrameStateInfo. Make sure to take it into account in this equality
    // function, and update the static_assert.
    const { assert!(size_of::<FrameStateInfo>() == 24) };
    FrameStateInfo::type_(lhs) == FrameStateInfo::type_(rhs)
        && FrameStateInfo::bailout_id(lhs).op_eq(FrameStateInfo::bailout_id(rhs))
        && FrameStateInfo::state_combine(lhs).op_eq(FrameStateInfo::state_combine(rhs))
        && (FrameStateInfo::function_info(lhs) == FrameStateInfo::function_info(rhs)
            || op_eq_FrameStateFunctionInfo_ref(FrameStateInfo::function_info(lhs), FrameStateInfo::function_info(rhs)))
}

pub unsafe fn op_ne(lhs: *const FrameStateInfo, rhs: *const FrameStateInfo) -> bool { !op_eq(lhs, rhs) }

pub unsafe fn hash_value(info: *const FrameStateInfo) -> usize {
    hash_combine_i32_ae29(
        FrameStateInfo::type_(info),
        &FrameStateInfo::bailout_id(info),
        &FrameStateInfo::state_combine(info),
    )
}

pub unsafe fn op_shl(os: *mut ostream, type_: FrameStateType) -> *mut ostream {
    match type_ {
        frame_state_type::kUnoptimizedFunction => {
            op_shl_char_traits_i8_i8_ptr(os, c"UNOPTIMIZED_FRAME".as_ptr());
        }
        frame_state_type::kInlinedExtraArguments => {
            op_shl_char_traits_i8_i8_ptr(os, c"INLINED_EXTRA_ARGUMENTS".as_ptr());
        }
        frame_state_type::kConstructCreateStub => {
            op_shl_char_traits_i8_i8_ptr(os, c"CONSTRUCT_CREATE_STUB".as_ptr());
        }
        frame_state_type::kConstructInvokeStub => {
            op_shl_char_traits_i8_i8_ptr(os, c"CONSTRUCT_INVOKE_STUB".as_ptr());
        }
        frame_state_type::kBuiltinContinuation => {
            op_shl_char_traits_i8_i8_ptr(os, c"BUILTIN_CONTINUATION_FRAME".as_ptr());
        }
        frame_state_type::kWasmInlinedIntoJS => {
            op_shl_char_traits_i8_i8_ptr(os, c"WASM_INLINED_INTO_JS_FRAME".as_ptr());
        }
        frame_state_type::kJSToWasmBuiltinContinuation => {
            op_shl_char_traits_i8_i8_ptr(os, c"JS_TO_WASM_BUILTIN_CONTINUATION_FRAME".as_ptr());
        }
        frame_state_type::kLiftoffFunction => {
            op_shl_char_traits_i8_i8_ptr(os, c"LIFTOFF_FRAME".as_ptr());
        }
        frame_state_type::kJavaScriptBuiltinContinuation => {
            op_shl_char_traits_i8_i8_ptr(os, c"JAVASCRIPT_BUILTIN_CONTINUATION_FRAME".as_ptr());
        }
        frame_state_type::kJavaScriptBuiltinContinuationWithCatch => {
            op_shl_char_traits_i8_i8_ptr(os, c"JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME".as_ptr());
        }
        _ => {}
    }
    os
}

pub unsafe fn op_shl_FrameStateInfo_ref(os: *mut ostream, info: *const FrameStateInfo) -> *mut ostream {
    op_shl_OutputFrameStateCombine_ref(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_BytecodeOffset(
                op_shl_char_traits_i8_i8_ptr(op_shl(os, FrameStateInfo::type_(info)), c", ".as_ptr()),
                FrameStateInfo::bailout_id(info),
            ),
            c", ".as_ptr(),
        ),
        &FrameStateInfo::state_combine(info),
    );
    let mut shared_info = DirectHandle::<SharedFunctionInfo>::new();
    if FrameStateInfo::shared_info(info).internal_ToHandle_T_const_35_257d1(&raw mut shared_info) {
        crate::src::objects::objects::op_shl(
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()),
            &Brief::new::<1>(shared_info.internal_op_deref_const_6bcd5().base.base),
        );
    }
    os
}

/// Lazy deopt points where the frame state is associated with a call get an
/// additional parameter for the return result from the call. The return result
/// is added by the deoptimizer and not explicitly specified in the frame state.
/// Lazy deopt points which can catch exceptions further get an additional
/// parameter, namely the exception thrown. The exception is also added by the
/// deoptimizer.
pub unsafe fn DeoptimizerParameterCountFor(mode: ContinuationFrameStateMode) -> u8 {
    match mode {
        continuation_frame_state_mode::EAGER => return 0,
        continuation_frame_state_mode::LAZY => return 1,
        continuation_frame_state_mode::LAZY_WITH_CATCH => return 2,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn CreateBuiltinContinuationFrameStateCommon(
    jsgraph: *mut JSGraph,
    frame_type: FrameStateType,
    name: Builtin,
    closure: *mut Node,
    context: *mut Node,
    parameters: *const *mut Node,
    parameter_count: i32,
    outer_frame_state: *mut Node,
    shared: Handle<SharedFunctionInfo>,
    signature: *const CanonicalSig,
) -> FrameState {
    let graph = MachineGraph::graph(jsgraph as *const MachineGraph);
    let common = MachineGraph::common(jsgraph as *const MachineGraph);
    let op_param = CommonOperatorBuilder::StateValues(common, parameter_count, SparseInputMask::Dense());
    let params_node = TFGraph::NewNode_i32(graph, op_param, parameter_count, parameters, false);
    let bailout_id = Builtins::GetContinuationBytecodeOffset(name);
    let state_info: *const FrameStateFunctionInfo = if !signature.is_null() {
        CommonOperatorBuilder::CreateJSToWasmFrameStateFunctionInfo(
            common,
            frame_type,
            parameter_count as u16,
            0,
            shared,
            signature,
        )
    } else {
        CommonOperatorBuilder::CreateFrameStateFunctionInfo(
            common,
            frame_type,
            parameter_count as u16,
            0,
            0,
            shared,
            Handle::<BytecodeArray>::new(),
        )
    };
    let op = CommonOperatorBuilder::FrameState(common, bailout_id, OutputFrameStateCombine::Ignore(), state_info);
    FrameState::new(TFGraph::NewNode_Node_ptr_8d9f(
        graph,
        op,
        params_node,
        JSGraph::EmptyStateValues(jsgraph),
        JSGraph::EmptyStateValues(jsgraph),
        context,
        closure,
        outer_frame_state,
    ))
}

pub unsafe fn CreateStubBuiltinContinuationFrameState(
    jsgraph: *mut JSGraph,
    name: Builtin,
    context: *mut Node,
    parameters: *const *mut Node,
    parameter_count: i32,
    outer_frame_state: *mut Node,
    mode: ContinuationFrameStateMode,
    signature: *const CanonicalSig,
) -> FrameState {
    let mut frame_state_type = frame_state_type::kBuiltinContinuation;
    if name == builtin::JSToWasmLazyDeoptContinuation {
        rt::check!(!signature.is_null(), V8_Fatal, c"(signature) != nullptr");
        frame_state_type = frame_state_type::kJSToWasmBuiltinContinuation;
    }
    CreateBuiltinContinuationFrameStateCommon(
        jsgraph,
        frame_state_type,
        name,
        JSGraph::UndefinedConstant(jsgraph).to_Node_ptr(),
        context,
        parameters,
        parameter_count,
        outer_frame_state,
        Handle::<SharedFunctionInfo>::new(),
        signature,
    )
}

pub unsafe fn CreateJSWasmCallBuiltinContinuationFrameState(
    jsgraph: *mut JSGraph,
    context: *mut Node,
    outer_frame_state: *mut Node,
    signature: *const CanonicalSig,
) -> FrameState {
    CreateStubBuiltinContinuationFrameState(
        jsgraph,
        builtin::JSToWasmLazyDeoptContinuation,
        context,
        std::ptr::null::<*mut Node>(),
        0,
        outer_frame_state,
        continuation_frame_state_mode::LAZY,
        signature,
    )
}

pub unsafe fn CreateJavaScriptBuiltinContinuationFrameState(
    jsgraph: *mut JSGraph,
    shared: SharedFunctionInfoRef,
    name: Builtin,
    target: *mut Node,
    context: *mut Node,
    stack_parameters: *const *mut Node,
    stack_parameter_count: i32,
    outer_frame_state: *mut Node,
    mode: ContinuationFrameStateMode,
) -> FrameState {
    // Depending on {mode}, final parameters are added by the deoptimizer
    // and aren't explicitly passed in the frame state.
    let argc = JSGraph::ConstantNoHole(jsgraph, Builtins::GetStackParameterCount(name) as f64);
    let new_target = JSGraph::UndefinedConstant(jsgraph).to_Node_ptr();
    let kFixedJSFrameRegisterParameters: i32 = 4;
    let mut actual_parameters = __Cr_vector_Node_ptr_6063a::new();
    let _actual_parameters = rt::guard(&raw mut actual_parameters);
    __Cr_vector_Node_ptr_6063a::__Cr_reserve_usize_4df19(
        &raw mut actual_parameters,
        stack_parameter_count.wrapping_add(kFixedJSFrameRegisterParameters) as usize,
    );
    // Stack parameters first. They must be first because the receiver is expected
    // to be the second value in the translation when creating stack crawls
    // (e.g. Error.stack) of optimized JavaScript frames.
    __Cr_vector_Node_ptr_6063a::__Cr_reserve_usize_4df19(&raw mut actual_parameters, stack_parameter_count as usize);
    for i in 0..stack_parameter_count {
        __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(
            &raw mut actual_parameters,
            *stack_parameters.offset(i as isize),
        );
    }
    // Register parameters follow stack parameters. The context will be added by
    // instruction selector during FrameState translation.
    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut actual_parameters, target); // kJavaScriptCallTargetRegister
    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut actual_parameters, new_target); // kJavaScriptCallNewTargetRegister
    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut actual_parameters, argc); // kJavaScriptCallArgCountRegister
    // The dispatch handle isn't used by the continuation builtins.
    let handle = JSGraph::ConstantNoHole(
        jsgraph,
        *StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(kInvalidDispatchHandle_.p()) as f64,
    );
    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut actual_parameters, handle); // kJavaScriptDispatchHandleRegister
    CreateBuiltinContinuationFrameStateCommon(
        jsgraph,
        if mode == continuation_frame_state_mode::LAZY_WITH_CATCH {
            frame_state_type::kJavaScriptBuiltinContinuationWithCatch
        } else {
            frame_state_type::kJavaScriptBuiltinContinuation
        },
        name,
        target,
        context,
        __Cr_vector_Node_ptr_6063a::op_index(&raw mut actual_parameters, 0),
        __Cr_vector_Node_ptr_6063a::size(&raw const actual_parameters) as i32,
        outer_frame_state,
        SharedFunctionInfoRef::object(&raw const shared),
        std::ptr::null::<CanonicalSig>(),
    )
}

pub unsafe fn CreateGenericLazyDeoptContinuationFrameState(
    graph: *mut JSGraph,
    shared: SharedFunctionInfoRef,
    target: *mut Node,
    context: *mut Node,
    receiver: *mut Node,
    outer_frame_state: *mut Node,
) -> FrameState {
    let mut stack_parameters: [*mut Node; 1] = [receiver];
    let stack_parameter_count = rt::len(&raw const stack_parameters) as i32;
    CreateJavaScriptBuiltinContinuationFrameState(
        graph,
        shared,
        builtin::GenericLazyDeoptContinuation,
        target,
        context,
        &raw mut stack_parameters as *const *mut Node,
        stack_parameter_count,
        outer_frame_state,
        continuation_frame_state_mode::LAZY,
    )
}

/// Creates GenericLazyDeoptContinuationFrameState if
/// --experimental-stack-trace-frames is enabled, returns outer_frame_state
/// otherwise.
pub unsafe fn CreateInlinedApiFunctionFrameState(
    graph: *mut JSGraph,
    shared: SharedFunctionInfoRef,
    target: *mut Node,
    context: *mut Node,
    receiver: *mut Node,
    outer_frame_state: *mut Node,
) -> *mut Node {
    outer_frame_state
}

/// Creates a FrameState otherwise identical to `frame_state` except the
/// OutputFrameStateCombine is changed.
pub unsafe fn CloneFrameState(
    jsgraph: *mut JSGraph,
    frame_state: FrameState,
    changed_state_combine: OutputFrameStateCombine,
) -> FrameState {
    let graph = MachineGraph::graph(jsgraph as *const MachineGraph);
    let common = MachineGraph::common(jsgraph as *const MachineGraph);
    let op = CommonOperatorBuilder::FrameState(
        common,
        FrameStateInfo::bailout_id(frame_state.frame_state_info()),
        changed_state_combine,
        FrameStateInfo::function_info(frame_state.frame_state_info()),
    );
    FrameState::new(TFGraph::NewNode_Node_ptr_8d33(
        graph,
        op,
        frame_state.parameters(),
        frame_state.locals(),
        frame_state.stack(),
        frame_state.context(),
        frame_state.function(),
        frame_state.outer_frame_state(),
    ))
}

/// Flag that describes how to combine the current environment with
/// the output of a node to obtain a framestate for lazy bailout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputFrameStateCombine {
    pub parameter_: usize,
}

impl OutputFrameStateCombine {
    pub const kInvalidIndex: usize = usize::MAX;

    #[inline]
    pub unsafe fn Ignore() -> Self { Self::new(Self::kInvalidIndex) }

    #[inline]
    pub unsafe fn PokeAt(index: usize) -> Self { Self::new(index) }

    #[inline]
    pub unsafe fn GetOffsetToPokeAt(self) -> usize { self.parameter_ }

    #[inline]
    pub unsafe fn IsOutputIgnored(self) -> bool { self.parameter_ == Self::kInvalidIndex }

    #[inline]
    pub unsafe fn ConsumedOutputCount(self) -> usize { (if self.IsOutputIgnored() { 0i32 } else { 1i32 }) as usize }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.parameter_ == other.parameter_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn new(parameter: usize) -> Self { Self { parameter_: parameter } }
}

/// The type of stack frame that a FrameState node represents.
pub type FrameStateType = i32;
pub mod frame_state_type {
    /// Represents an UnoptimizedJSFrame.
    pub const kUnoptimizedFunction: i32 = 0;
    /// Represents inlined extra arguments.
    pub const kInlinedExtraArguments: i32 = 1;
    /// Represents a frame created before creating a new
    /// object in the construct stub.
    pub const kConstructCreateStub: i32 = 2;
    /// Represents a frame created before invoking the
    /// constructor in the construct stub.
    pub const kConstructInvokeStub: i32 = 3;
    /// Represents a continuation to a stub.
    pub const kBuiltinContinuation: i32 = 4;
    /// Represents a lazy deopt continuation for a
    /// JS to Wasm call.
    pub const kJSToWasmBuiltinContinuation: i32 = 5;
    /// Represents a Wasm function inlined into a
    /// JS function.
    pub const kWasmInlinedIntoJS: i32 = 6;
    /// Represents an unoptimized (liftoff) wasm
    /// function.
    pub const kLiftoffFunction: i32 = 7;
    /// Represents a continuation to a JavaScipt
    /// builtin.
    pub const kJavaScriptBuiltinContinuation: i32 = 8;
    /// Represents a continuation to a
    /// JavaScipt builtin with a catch
    /// handler.
    pub const kJavaScriptBuiltinContinuationWithCatch: i32 = 9;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateFunctionInfo {
    pub type_: FrameStateType,
    pub parameter_count_: u16,
    pub max_arguments_: u16,
    pub local_count_: i32,
    pub wasm_liftoff_frame_size_: u32,
    pub wasm_function_index_: u32,
    pub shared_info_: Handle<SharedFunctionInfo>,
    pub bytecode_array_: MaybeHandle<BytecodeArray>,
}

impl FrameStateFunctionInfo {
    #[inline]
    pub unsafe fn new(
        type_: FrameStateType,
        parameter_count: u16,
        max_arguments: u16,
        local_count: i32,
        shared_info: Handle<SharedFunctionInfo>,
        bytecode_array: MaybeHandle<BytecodeArray>,
        wasm_liftoff_frame_size: u32,
        wasm_function_index: u32,
    ) -> Self {
        Self {
            type_,
            parameter_count_: parameter_count,
            max_arguments_: max_arguments,
            local_count_: local_count,
            wasm_liftoff_frame_size_: wasm_liftoff_frame_size,
            wasm_function_index_: wasm_function_index,
            shared_info_: shared_info,
            bytecode_array_: bytecode_array,
        }
    }

    #[inline]
    pub unsafe fn local_count(this: *const Self) -> i32 { (*this).local_count_ }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 { (*this).parameter_count_ }

    #[inline]
    pub unsafe fn parameter_count_without_receiver(this: *const Self) -> u16 {
        (*this).parameter_count_.wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn max_arguments(this: *const Self) -> u16 { (*this).max_arguments_ }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> Handle<SharedFunctionInfo> { (*this).shared_info_ }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> MaybeHandle<BytecodeArray> { (*this).bytecode_array_ }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> FrameStateType { (*this).type_ }

    #[inline]
    pub unsafe fn wasm_liftoff_frame_size(this: *const Self) -> u32 { (*this).wasm_liftoff_frame_size_ }

    #[inline]
    pub unsafe fn wasm_function_index(this: *const Self) -> u32 { (*this).wasm_function_index_ }

    #[inline]
    pub unsafe fn IsJSFunctionType(type_: FrameStateType) -> bool {
        // This must be in sync with TRANSLATION_JS_FRAME_OPCODE_LIST in
        // translation-opcode.h or bad things happen.
        type_ == frame_state_type::kUnoptimizedFunction
            || type_ == frame_state_type::kJavaScriptBuiltinContinuation
            || type_ == frame_state_type::kJavaScriptBuiltinContinuationWithCatch
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSToWasmFrameStateFunctionInfo {
    pub base: FrameStateFunctionInfo,
    pub signature_: *const CanonicalSig,
}

impl JSToWasmFrameStateFunctionInfo {
    #[inline]
    pub unsafe fn new(
        type_: FrameStateType,
        parameter_count: u16,
        local_count: i32,
        shared_info: Handle<SharedFunctionInfo>,
        signature: *const CanonicalSig,
    ) -> Self {
        Self {
            base: FrameStateFunctionInfo::new(
                type_,
                parameter_count,
                0,
                local_count,
                shared_info,
                MaybeHandle::<BytecodeArray>::new(),
                0,
                u32::MAX,
            ),
            signature_: signature,
        }
    }

    #[inline]
    pub unsafe fn signature(this: *const Self) -> *const CanonicalSig { (*this).signature_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateInfo {
    pub bailout_id_: BytecodeOffset,
    pub frame_state_combine_: OutputFrameStateCombine,
    pub info_: *const FrameStateFunctionInfo,
}

impl FrameStateInfo {
    #[inline]
    pub unsafe fn new(
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        info: *const FrameStateFunctionInfo,
    ) -> Self {
        Self { bailout_id_: bailout_id, frame_state_combine_: state_combine, info_: info }
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> FrameStateType { FrameStateFunctionInfo::type_((*this).info_) }

    #[inline]
    pub unsafe fn bailout_id(this: *const Self) -> BytecodeOffset { (*this).bailout_id_ }

    #[inline]
    pub unsafe fn state_combine(this: *const Self) -> OutputFrameStateCombine { (*this).frame_state_combine_ }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> MaybeHandle<SharedFunctionInfo> {
        MaybeHandle::<SharedFunctionInfo>::new_T_39::<SharedFunctionInfo>(FrameStateFunctionInfo::shared_info(
            (*this).info_,
        ))
    }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> MaybeHandle<BytecodeArray> {
        FrameStateFunctionInfo::bytecode_array((*this).info_)
    }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 { FrameStateFunctionInfo::parameter_count((*this).info_) }

    #[inline]
    pub unsafe fn parameter_count_without_receiver(this: *const Self) -> u16 {
        FrameStateFunctionInfo::parameter_count_without_receiver((*this).info_)
    }

    #[inline]
    pub unsafe fn max_arguments(this: *const Self) -> u16 { FrameStateFunctionInfo::max_arguments((*this).info_) }

    #[inline]
    pub unsafe fn local_count(this: *const Self) -> i32 { FrameStateFunctionInfo::local_count((*this).info_) }

    #[inline]
    pub unsafe fn stack_count(this: *const Self) -> i32 {
        if Self::type_(this) == frame_state_type::kUnoptimizedFunction { 1 } else { 0 }
    }

    #[inline]
    pub unsafe fn function_info(this: *const Self) -> *const FrameStateFunctionInfo { (*this).info_ }
}

pub type ContinuationFrameStateMode = i32;
pub mod continuation_frame_state_mode {
    pub const EAGER: i32 = 0;
    pub const LAZY: i32 = 1;
    pub const LAZY_WITH_CATCH: i32 = 2;
}
