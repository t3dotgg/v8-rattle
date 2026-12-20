// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/frame-states.cc, src/compiler/frame-states.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::vector::vector;
use crate::src::base::hashing::{HashValueWithCreateArrayParameters, hash_value_usize};
use crate::src::base::logging::check_not_null;
use crate::src::base::macros::arraysize_2;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::common::globals::INVALID_DISPATCH_HANDLE_STATIC;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, FrameState, SparseInputMask};
use crate::src::compiler::heap_refs::SharedFunctionInfoRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::OpShl;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::hashing::hash_combine_i32_output_frame_state_combine;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::objects::{Brief, print_brief};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::utils::{BytecodeOffset, print_bytecode_offset};
use crate::src::wasm::value_type::CanonicalSig;
#[cfg(feature = "dchecks")]
use crate::{src::compiler::opcodes::IrOpcodeValue, src::compiler::operator::Operator};

/// Flag that describes how to combine the current environment with
/// the output of a node to obtain a framestate for lazy bailout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputFrameStateCombine {
    pub parameter: usize,
}

impl OutputFrameStateCombine {
    pub const INVALID_INDEX: usize = usize::MAX;

    #[inline]
    pub unsafe fn ignore() -> Self { Self::new(Self::INVALID_INDEX) }

    #[inline]
    pub unsafe fn poke_at(index: usize) -> Self { Self::new(index) }

    #[inline]
    // DCHECK_NE(parameter, INVALID_INDEX);
    pub unsafe fn get_offset_to_poke_at(self) -> usize { self.parameter }

    #[inline]
    pub unsafe fn is_output_ignored(self) -> bool { self.parameter == Self::INVALID_INDEX }

    #[inline]
    pub unsafe fn consumed_output_count(self) -> usize { (if self.is_output_ignored() { 0i32 } else { 1i32 }) as usize }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.parameter == other.parameter }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn new(parameter: usize) -> Self { Self { parameter } }
}

/// The type of stack frame that a FrameState node represents.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FrameStateType {
    /// Represents an UnoptimizedJSFrame.
    UnoptimizedFunction,
    /// Represents inlined extra arguments.
    InlinedExtraArguments,
    /// Represents a frame created before creating a new
    /// object in the construct stub.
    ConstructCreateStub,
    /// Represents a frame created before invoking the
    /// constructor in the construct stub.
    ConstructInvokeStub,
    /// Represents a continuation to a stub.
    BuiltinContinuation,
    /// Represents a lazy deopt continuation for a
    /// JS to Wasm call.
    JSToWasmBuiltinContinuation,
    /// Represents a Wasm function inlined into a
    /// JS function.
    WasmInlinedIntoJS,
    /// Represents an unoptimized (liftoff) wasm
    /// function.
    LiftoffFunction,
    /// Represents a continuation to a JavaScipt
    /// builtin.
    JavaScriptBuiltinContinuation,
    /// Represents a continuation to a
    /// JavaScipt builtin with a catch
    /// handler.
    JavaScriptBuiltinContinuationWithCatch,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateFunctionInfo {
    pub type_: FrameStateType,
    pub parameter_count: u16,
    pub max_arguments: u16,
    pub local_count: i32,
    pub wasm_liftoff_frame_size: u32,
    pub wasm_function_index: u32,
    pub shared_info: Handle<SharedFunctionInfo>,
    pub bytecode_array: MaybeHandle<BytecodeArray>,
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
            parameter_count,
            max_arguments,
            local_count,
            wasm_liftoff_frame_size,
            wasm_function_index,
            shared_info,
            bytecode_array,
        }
    }

    #[inline]
    pub unsafe fn local_count(this: *const Self) -> i32 { (*this).local_count }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 { (*this).parameter_count }

    #[inline]
    // DCHECK_GT(parameter_count, 0);
    pub unsafe fn parameter_count_without_receiver(this: *const Self) -> u16 { (*this).parameter_count.wrapping_sub(1) }

    #[inline]
    pub unsafe fn max_arguments(this: *const Self) -> u16 { (*this).max_arguments }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> Handle<SharedFunctionInfo> { (*this).shared_info }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> MaybeHandle<BytecodeArray> { (*this).bytecode_array }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> FrameStateType { (*this).type_ }

    #[inline]
    pub unsafe fn wasm_liftoff_frame_size(this: *const Self) -> u32 { (*this).wasm_liftoff_frame_size }

    #[inline]
    pub unsafe fn wasm_function_index(this: *const Self) -> u32 { (*this).wasm_function_index }

    #[inline]
    pub unsafe fn is_js_function_type(type_: FrameStateType) -> bool {
        // This must be in sync with TRANSLATION_JS_FRAME_OPCODE_LIST in
        // translation-opcode.h or bad things happen.
        matches!(
            type_,
            FrameStateType::UnoptimizedFunction
                | FrameStateType::JavaScriptBuiltinContinuation
                | FrameStateType::JavaScriptBuiltinContinuationWithCatch
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSToWasmFrameStateFunctionInfo {
    pub base: FrameStateFunctionInfo,
    pub signature: *const CanonicalSig,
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
        rt::dcheck!(!signature.is_null());
        Self {
            base: FrameStateFunctionInfo::new(
                type_,
                parameter_count,
                0,
                local_count,
                shared_info,
                MaybeHandle::new(),
                0,
                u32::MAX,
            ),
            signature,
        }
    }

    #[inline]
    pub unsafe fn signature(this: *const Self) -> *const CanonicalSig { (*this).signature }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateInfo {
    pub bailout_id: BytecodeOffset,
    pub frame_state_combine: OutputFrameStateCombine,
    pub info: *const FrameStateFunctionInfo,
}

impl FrameStateInfo {
    #[inline]
    // DCHECK_NOT_NULL(info);
    pub unsafe fn new(
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        info: *const FrameStateFunctionInfo,
    ) -> Self {
        Self { bailout_id, frame_state_combine: state_combine, info }
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> FrameStateType { FrameStateFunctionInfo::type_((*this).info) }

    #[inline]
    pub unsafe fn bailout_id(this: *const Self) -> BytecodeOffset { (*this).bailout_id }

    #[inline]
    pub unsafe fn state_combine(this: *const Self) -> OutputFrameStateCombine { (*this).frame_state_combine }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> MaybeHandle<SharedFunctionInfo> {
        MaybeHandle::from_handle(FrameStateFunctionInfo::shared_info((*this).info))
    }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> MaybeHandle<BytecodeArray> {
        FrameStateFunctionInfo::bytecode_array((*this).info)
    }

    #[inline]
    // DCHECK_NOT_NULL(info);
    pub unsafe fn parameter_count(this: *const Self) -> u16 { FrameStateFunctionInfo::parameter_count((*this).info) }

    #[inline]
    // DCHECK_NOT_NULL(info);
    pub unsafe fn parameter_count_without_receiver(this: *const Self) -> u16 {
        FrameStateFunctionInfo::parameter_count_without_receiver((*this).info)
    }

    #[inline]
    // DCHECK_NOT_NULL(info);
    pub unsafe fn max_arguments(this: *const Self) -> u16 { FrameStateFunctionInfo::max_arguments((*this).info) }

    #[inline]
    // DCHECK_NOT_NULL(info);
    pub unsafe fn local_count(this: *const Self) -> i32 { FrameStateFunctionInfo::local_count((*this).info) }

    #[inline]
    pub unsafe fn stack_count(this: *const Self) -> i32 {
        if matches!(Self::type_(this), FrameStateType::UnoptimizedFunction) { 1 } else { 0 }
    }

    #[inline]
    pub unsafe fn function_info(this: *const Self) -> *const FrameStateFunctionInfo { (*this).info }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContinuationFrameStateMode {
    EAGER,
    LAZY,
    LAZY_WITH_CATCH,
}

pub unsafe fn hash_value(sc: *const OutputFrameStateCombine) -> usize { hash_value_usize((*sc).parameter) }

rt::forward!(*const OutputFrameStateCombine as HashValueWithCreateArrayParameters: hash_value(sc: Self) -> usize = hash_value);

pub unsafe fn print_output_frame_state_combine(os: *mut ostream, sc: *const OutputFrameStateCombine) -> *mut ostream {
    if (*sc).parameter == OutputFrameStateCombine::INVALID_INDEX {
        return print_str(os, c"Ignore".as_ptr());
    }
    print_str(ostream::shl_usize(print_str(os, c"PokeAt(".as_ptr()), (*sc).parameter), c")".as_ptr())
}

pub unsafe fn eq(lhs: *const FrameStateFunctionInfo, rhs: *const FrameStateFunctionInfo) -> bool {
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
    // JSToWasmFrameStateFunctionInfo has an additional signature field.
    // Two frame states with different wasm signatures must not compare equal,
    // otherwise CSE/GVN can merge them and the deoptimizer will use the wrong
    // signature to materialize the continuation frame.
    if matches!(FrameStateFunctionInfo::type_(lhs), FrameStateType::JSToWasmBuiltinContinuation)
        && matches!(FrameStateFunctionInfo::type_(rhs), FrameStateType::JSToWasmBuiltinContinuation)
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

pub unsafe fn eq_frame_state_info(lhs: *const FrameStateInfo, rhs: *const FrameStateInfo) -> bool {
    // If this static_assert fails, then you've probably added a new field to
    // FrameStateInfo. Make sure to take it into account in this equality
    // function, and update the static_assert.
    const { assert!(size_of::<FrameStateInfo>() == 24) };
    FrameStateInfo::type_(lhs) == FrameStateInfo::type_(rhs)
        && FrameStateInfo::bailout_id(lhs).eq(FrameStateInfo::bailout_id(rhs))
        && FrameStateInfo::state_combine(lhs).eq(FrameStateInfo::state_combine(rhs))
        && (FrameStateInfo::function_info(lhs) == FrameStateInfo::function_info(rhs)
            || eq(FrameStateInfo::function_info(lhs), FrameStateInfo::function_info(rhs)))
}

pub unsafe fn ne(lhs: *const FrameStateInfo, rhs: *const FrameStateInfo) -> bool { !eq_frame_state_info(lhs, rhs) }

pub unsafe fn hash_value_frame_state_info(info: *const FrameStateInfo) -> usize {
    hash_combine_i32_output_frame_state_combine(
        FrameStateInfo::type_(info) as i32,
        &FrameStateInfo::bailout_id(info),
        &FrameStateInfo::state_combine(info),
    )
}

rt::forward!(*const FrameStateInfo as HashValueWithCreateArrayParameters: hash_value(info: Self) -> usize = hash_value_frame_state_info);

pub unsafe fn print_frame_state_type(os: *mut ostream, type_: FrameStateType) -> *mut ostream {
    match type_ {
        FrameStateType::UnoptimizedFunction => {
            print_str(os, c"UNOPTIMIZED_FRAME".as_ptr());
        }
        FrameStateType::InlinedExtraArguments => {
            print_str(os, c"INLINED_EXTRA_ARGUMENTS".as_ptr());
        }
        FrameStateType::ConstructCreateStub => {
            print_str(os, c"CONSTRUCT_CREATE_STUB".as_ptr());
        }
        FrameStateType::ConstructInvokeStub => {
            print_str(os, c"CONSTRUCT_INVOKE_STUB".as_ptr());
        }
        FrameStateType::BuiltinContinuation => {
            print_str(os, c"BUILTIN_CONTINUATION_FRAME".as_ptr());
        }
        FrameStateType::WasmInlinedIntoJS => {
            print_str(os, c"WASM_INLINED_INTO_JS_FRAME".as_ptr());
        }
        FrameStateType::JSToWasmBuiltinContinuation => {
            print_str(os, c"JS_TO_WASM_BUILTIN_CONTINUATION_FRAME".as_ptr());
        }
        FrameStateType::LiftoffFunction => {
            print_str(os, c"LIFTOFF_FRAME".as_ptr());
        }
        FrameStateType::JavaScriptBuiltinContinuation => {
            print_str(os, c"JAVASCRIPT_BUILTIN_CONTINUATION_FRAME".as_ptr());
        }
        FrameStateType::JavaScriptBuiltinContinuationWithCatch => {
            print_str(os, c"JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME".as_ptr());
        }
    }
    os
}

pub unsafe fn print_frame_state_info(os: *mut ostream, info: *const FrameStateInfo) -> *mut ostream {
    print_output_frame_state_combine(
        print_str(
            print_bytecode_offset(
                print_str(print_frame_state_type(os, FrameStateInfo::type_(info)), c", ".as_ptr()),
                FrameStateInfo::bailout_id(info),
            ),
            c", ".as_ptr(),
        ),
        &FrameStateInfo::state_combine(info),
    );
    let mut shared_info = DirectHandle::<SharedFunctionInfo>::new();
    if FrameStateInfo::shared_info(info).to_handle_direct_handle(&raw mut shared_info) {
        print_brief(print_str(os, c", ".as_ptr()), &Brief::new(shared_info.deref().base.base));
    }
    os
}

rt::forward!(*mut ostream as OpShl<*const FrameStateInfo>: op_shl(os: Self, info: *const FrameStateInfo) -> Self = print_frame_state_info);

/// Lazy deopt points where the frame state is associated with a call get an
/// additional parameter for the return result from the call. The return result
/// is added by the deoptimizer and not explicitly specified in the frame state.
/// Lazy deopt points which can catch exceptions further get an additional
/// parameter, namely the exception thrown. The exception is also added by the
/// deoptimizer.
pub unsafe fn deoptimizer_parameter_count_for(mode: ContinuationFrameStateMode) -> u8 {
    match mode {
        ContinuationFrameStateMode::EAGER => 0,
        ContinuationFrameStateMode::LAZY => 1,
        ContinuationFrameStateMode::LAZY_WITH_CATCH => 2,
    }
}

pub unsafe fn create_builtin_continuation_frame_state_common(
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
    let op_param = CommonOperatorBuilder::state_values(common, parameter_count, SparseInputMask::dense());
    let params_node = TFGraph::new_node_with_input_count(graph, op_param, parameter_count, parameters, false);
    let bailout_id = Builtins::GetContinuationBytecodeOffset(name);
    let state_info: *const FrameStateFunctionInfo = if !signature.is_null() {
        CommonOperatorBuilder::create_js_to_wasm_frame_state_function_info(
            common,
            frame_type,
            parameter_count as u16,
            0,
            shared,
            signature,
        )
    } else {
        CommonOperatorBuilder::create_frame_state_function_info(
            common,
            frame_type,
            parameter_count as u16,
            0,
            0,
            shared,
            Handle::new(),
        )
    };
    let op = CommonOperatorBuilder::frame_state(common, bailout_id, OutputFrameStateCombine::ignore(), state_info);
    FrameState::new(TFGraph::new_node_untagged_t(
        graph,
        op,
        params_node,
        JSGraph::empty_state_values(jsgraph),
        JSGraph::empty_state_values(jsgraph),
        context,
        closure,
        outer_frame_state,
    ))
}

pub unsafe fn create_stub_builtin_continuation_frame_state(
    jsgraph: *mut JSGraph,
    name: Builtin,
    context: *mut Node,
    parameters: *const *mut Node,
    parameter_count: i32,
    outer_frame_state: *mut Node,
    mode: ContinuationFrameStateMode,
    signature: *const CanonicalSig,
) -> FrameState {
    let mut frame_state_type = FrameStateType::BuiltinContinuation;
    if name == builtin::JSToWasmLazyDeoptContinuation {
        check_not_null!(signature, c"(signature) != nullptr");
        frame_state_type = FrameStateType::JSToWasmBuiltinContinuation;
    }
    create_builtin_continuation_frame_state_common(
        jsgraph,
        frame_state_type,
        name,
        JSGraph::undefined_constant(jsgraph).to_node_ptr(),
        context,
        parameters,
        parameter_count,
        outer_frame_state,
        Handle::new(),
        signature,
    )
}

pub unsafe fn create_js_wasm_call_builtin_continuation_frame_state(
    jsgraph: *mut JSGraph,
    context: *mut Node,
    outer_frame_state: *mut Node,
    signature: *const CanonicalSig,
) -> FrameState {
    create_stub_builtin_continuation_frame_state(
        jsgraph,
        builtin::JSToWasmLazyDeoptContinuation,
        context,
        ptr::null(),
        0,
        outer_frame_state,
        ContinuationFrameStateMode::LAZY,
        signature,
    )
}

pub unsafe fn create_java_script_builtin_continuation_frame_state(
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
    rt::dcheck!(
        Builtins::GetStackParameterCount(name)
            == stack_parameter_count.wrapping_add(deoptimizer_parameter_count_for(mode) as i32)
    );
    let argc = JSGraph::constant_no_hole(jsgraph, Builtins::GetStackParameterCount(name) as f64);
    let new_target = JSGraph::undefined_constant(jsgraph).to_node_ptr();
    let fixed_js_frame_register_parameters: i32 = 4;
    rt::dcheck!(
        Builtins::CallInterfaceDescriptorFor(name).get_register_parameter_count() == fixed_js_frame_register_parameters
    );
    rt::scoped!(
        vector<*mut Node, allocator<*mut Node>>,
        actual_parameters = vector::<*mut Node, allocator<*mut Node>>::new()
    );
    vector::reserve(
        &raw mut actual_parameters,
        stack_parameter_count.wrapping_add(fixed_js_frame_register_parameters) as usize,
    );
    // Stack parameters first. They must be first because the receiver is expected
    // to be the second value in the translation when creating stack crawls
    // (e.g. Error.stack) of optimized JavaScript frames.
    vector::reserve(&raw mut actual_parameters, stack_parameter_count as usize);
    for i in 0..stack_parameter_count {
        vector::push_back_copy(&raw mut actual_parameters, *stack_parameters.offset(i as isize));
    }
    // Register parameters follow stack parameters. The context will be added by
    // instruction selector during FrameState translation.
    vector::push_back_copy(&raw mut actual_parameters, target); // JAVA_SCRIPT_CALL_TARGET_REGISTER
    vector::push_back_copy(&raw mut actual_parameters, new_target); // JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER
    vector::push_back_copy(&raw mut actual_parameters, argc); // JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER
    // The dispatch handle isn't used by the continuation builtins.
    let handle =
        JSGraph::constant_no_hole(jsgraph, *JSDispatchHandle::value(INVALID_DISPATCH_HANDLE_STATIC.p()) as f64);
    vector::push_back_copy(&raw mut actual_parameters, handle); // kJavaScriptDispatchHandleRegister
    create_builtin_continuation_frame_state_common(
        jsgraph,
        if matches!(mode, ContinuationFrameStateMode::LAZY_WITH_CATCH) {
            FrameStateType::JavaScriptBuiltinContinuationWithCatch
        } else {
            FrameStateType::JavaScriptBuiltinContinuation
        },
        name,
        target,
        context,
        vector::index_mut(&raw mut actual_parameters, 0),
        vector::size(&raw const actual_parameters) as i32,
        outer_frame_state,
        SharedFunctionInfoRef::object(&raw const shared),
        ptr::null(),
    )
}

pub unsafe fn create_generic_lazy_deopt_continuation_frame_state(
    graph: *mut JSGraph,
    shared: SharedFunctionInfoRef,
    target: *mut Node,
    context: *mut Node,
    receiver: *mut Node,
    outer_frame_state: *mut Node,
) -> FrameState {
    let mut stack_parameters: [*mut Node; 1] = [receiver];
    let stack_parameter_count = arraysize_2!(stack_parameters);
    create_java_script_builtin_continuation_frame_state(
        graph,
        shared,
        builtin::GenericLazyDeoptContinuation,
        target,
        context,
        &raw mut stack_parameters as *const *mut Node,
        stack_parameter_count,
        outer_frame_state,
        ContinuationFrameStateMode::LAZY,
    )
}

/// Creates GenericLazyDeoptContinuationFrameState if
/// --experimental-stack-trace-frames is enabled, returns outer_frame_state
/// otherwise.
pub unsafe fn create_inlined_api_function_frame_state(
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
pub unsafe fn clone_frame_state(
    jsgraph: *mut JSGraph,
    frame_state: FrameState,
    changed_state_combine: OutputFrameStateCombine,
) -> FrameState {
    let graph = MachineGraph::graph(jsgraph as *const MachineGraph);
    let common = MachineGraph::common(jsgraph as *const MachineGraph);
    rt::dcheck!(IrOpcodeValue::FrameState as i32 == Operator::opcode(Node::op(frame_state.base.base.arrow())) as i32);
    let op = CommonOperatorBuilder::frame_state(
        common,
        FrameStateInfo::bailout_id(frame_state.frame_state_info()),
        changed_state_combine,
        FrameStateInfo::function_info(frame_state.frame_state_info()),
    );
    FrameState::new(TFGraph::new_node_with_6_nodes(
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
