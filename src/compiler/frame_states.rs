// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/frame-states.cc, src/compiler/frame-states.h

use crate::builtin_definitions::builtin;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::vector::vector;
use crate::src::base::hashing::{HashValueWithValue, hash_value_usize};
use crate::src::base::logging::check_not_null;
use crate::src::base::macros::arraysize_2;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::common::globals::INVALID_DISPATCH_HANDLE_STATIC;
use crate::src::compiler::common_operator::{FrameState, SparseInputMask};
use crate::src::compiler::heap_refs::SharedFunctionInfoRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::OpShl;
use crate::src::compiler::turboshaft::operations::EqWithLhs;
use crate::src::copies::base::hashing::hash_combine_bytecode_offset;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::objects::{Brief, print_brief};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::utils::{BytecodeOffset, print_bytecode_offset};
use crate::src::wasm::value_type::CanonicalSig;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::opcodes::IrOpcodeValue};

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
    pub shared_info: Handle_2<SharedFunctionInfo>,
    pub bytecode_array: MaybeHandle<BytecodeArray>,
}

impl FrameStateFunctionInfo {
    #[inline]
    pub unsafe fn new(
        type_: FrameStateType,
        parameter_count: u16,
        max_arguments: u16,
        local_count: i32,
        shared_info: Handle_2<SharedFunctionInfo>,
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
    pub unsafe fn local_count(&self) -> i32 { self.local_count }

    #[inline]
    pub unsafe fn parameter_count(&self) -> u16 { self.parameter_count }

    #[inline]
    // DCHECK_GT(parameter_count, 0);
    pub unsafe fn parameter_count_without_receiver(&self) -> u16 { self.parameter_count.wrapping_sub(1) }

    #[inline]
    pub unsafe fn max_arguments(&self) -> u16 { self.max_arguments }

    #[inline]
    pub unsafe fn shared_info(&self) -> Handle_2<SharedFunctionInfo> { self.shared_info }

    #[inline]
    pub unsafe fn bytecode_array(&self) -> MaybeHandle<BytecodeArray> { self.bytecode_array }

    #[inline]
    pub unsafe fn type_(&self) -> FrameStateType { self.type_ }

    #[inline]
    pub unsafe fn wasm_liftoff_frame_size(&self) -> u32 { self.wasm_liftoff_frame_size }

    #[inline]
    pub unsafe fn wasm_function_index(&self) -> u32 { self.wasm_function_index }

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
    pub signature: Ptr<CanonicalSig>,
}

rt::derives!(JSToWasmFrameStateFunctionInfo, base: FrameStateFunctionInfo);

impl JSToWasmFrameStateFunctionInfo {
    #[inline]
    pub unsafe fn new(
        type_: FrameStateType,
        parameter_count: u16,
        local_count: i32,
        shared_info: Handle_2<SharedFunctionInfo>,
        signature: Ptr<CanonicalSig>,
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
    pub unsafe fn signature(&self) -> Ptr<CanonicalSig> { self.signature }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateInfo {
    pub bailout_id: BytecodeOffset,
    pub frame_state_combine: OutputFrameStateCombine,
    pub info: Ptr<FrameStateFunctionInfo>,
}

impl FrameStateInfo {
    #[inline]
    // DCHECK_NOT_NULL(info);
    pub unsafe fn new(
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        info: Ptr<FrameStateFunctionInfo>,
    ) -> Self {
        Self { bailout_id, frame_state_combine: state_combine, info }
    }

    #[inline]
    pub unsafe fn type_(&self) -> FrameStateType { self.info.type_() }

    #[inline]
    pub unsafe fn bailout_id(&self) -> BytecodeOffset { self.bailout_id }

    #[inline]
    pub unsafe fn state_combine(&self) -> OutputFrameStateCombine { self.frame_state_combine }

    #[inline]
    pub unsafe fn shared_info(&self) -> MaybeHandle<SharedFunctionInfo> {
        MaybeHandle::from_handle(self.info.shared_info())
    }

    #[inline]
    pub unsafe fn bytecode_array(&self) -> MaybeHandle<BytecodeArray> { self.info.bytecode_array() }

    #[inline]
    // DCHECK_NOT_NULL(info);
    pub unsafe fn parameter_count(&self) -> u16 { self.info.parameter_count() }

    #[inline]
    // DCHECK_NOT_NULL(info);
    pub unsafe fn parameter_count_without_receiver(&self) -> u16 { self.info.parameter_count_without_receiver() }

    #[inline]
    // DCHECK_NOT_NULL(info);
    pub unsafe fn max_arguments(&self) -> u16 { self.info.max_arguments() }

    #[inline]
    // DCHECK_NOT_NULL(info);
    pub unsafe fn local_count(&self) -> i32 { self.info.local_count() }

    #[inline]
    pub unsafe fn stack_count(&self) -> i32 {
        if matches!(self.type_(), FrameStateType::UnoptimizedFunction) { 1 } else { 0 }
    }

    #[inline]
    pub unsafe fn function_info(&self) -> Ptr<FrameStateFunctionInfo> { self.info }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContinuationFrameStateMode {
    EAGER,
    LAZY,
    LAZY_WITH_CATCH,
}

pub unsafe fn hash_value(sc: Ptr<OutputFrameStateCombine>) -> usize { hash_value_usize(sc.parameter) }

rt::forward!(Ptr<OutputFrameStateCombine> as HashValueWithValue: hash_value(sc: Self) -> usize = hash_value);

pub unsafe fn print_output_frame_state_combine(os: Ptr<ostream>, sc: Ptr<OutputFrameStateCombine>) -> Ptr<ostream> {
    if sc.parameter == OutputFrameStateCombine::INVALID_INDEX {
        return print_str(os, c"Ignore".p());
    }
    print_str(print_str(os, c"PokeAt(".p()).shl_usize(sc.parameter), c")".p())
}

pub unsafe fn eq(lhs: Ptr<FrameStateFunctionInfo>, rhs: Ptr<FrameStateFunctionInfo>) -> bool {
    // If these static_asserts fail, then you've probably added a new field to
    // FrameStateFunctionInfo or JSToWasmFrameStateFunctionInfo. Make sure to
    // take it into account in this function, and update the static_assert.

    const { assert!(size_of::<FrameStateFunctionInfo>() == 40) };
    const { assert!(size_of::<JSToWasmFrameStateFunctionInfo>() == 48) };
    if lhs.wasm_liftoff_frame_size() != rhs.wasm_liftoff_frame_size()
        || lhs.wasm_function_index() != rhs.wasm_function_index()
    {
        return false;
    }
    // JSToWasmFrameStateFunctionInfo has an additional signature field.
    // Two frame states with different wasm signatures must not compare equal,
    // otherwise CSE/GVN can merge them and the deoptimizer will use the wrong
    // signature to materialize the continuation frame.
    if matches!(lhs.type_(), FrameStateType::JSToWasmBuiltinContinuation)
        && matches!(rhs.type_(), FrameStateType::JSToWasmBuiltinContinuation)
    {
        if lhs.cast::<JSToWasmFrameStateFunctionInfo>().signature()
            != rhs.cast::<JSToWasmFrameStateFunctionInfo>().signature()
        {
            return false;
        }
    }
    lhs.type_() == rhs.type_()
        && lhs.parameter_count() == rhs.parameter_count()
        && lhs.max_arguments() == rhs.max_arguments()
        && lhs.local_count() == rhs.local_count()
        && lhs.shared_info().equals(rhs.shared_info())
        && lhs.bytecode_array().equals(rhs.bytecode_array())
}

pub unsafe fn eq_frame_state_info(lhs: Ptr<FrameStateInfo>, rhs: Ptr<FrameStateInfo>) -> bool {
    // If this static_assert fails, then you've probably added a new field to
    // FrameStateInfo. Make sure to take it into account in this equality
    // function, and update the static_assert.
    const { assert!(size_of::<FrameStateInfo>() == 24) };
    lhs.type_() == rhs.type_()
        && lhs.bailout_id().eq(rhs.bailout_id())
        && lhs.state_combine().eq(rhs.state_combine())
        && (lhs.function_info() == rhs.function_info() || eq(lhs.function_info(), rhs.function_info()))
}

rt::forward!(Ptr<FrameStateInfo> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_frame_state_info);

pub unsafe fn ne(lhs: Ptr<FrameStateInfo>, rhs: Ptr<FrameStateInfo>) -> bool { !eq_frame_state_info(lhs, rhs) }

pub unsafe fn hash_value_frame_state_info(info: Ptr<FrameStateInfo>) -> usize {
    hash_combine_bytecode_offset(
        info.type_() as i32,
        Ptr::to(&mut info.bailout_id()),
        Ptr::to(&mut info.state_combine()),
    )
}

rt::forward!(Ptr<FrameStateInfo> as HashValueWithValue: hash_value(info: Self) -> usize = hash_value_frame_state_info);

pub unsafe fn print_frame_state_type(os: Ptr<ostream>, type_: FrameStateType) -> Ptr<ostream> {
    match type_ {
        FrameStateType::UnoptimizedFunction => {
            print_str(os, c"UNOPTIMIZED_FRAME".p());
        }
        FrameStateType::InlinedExtraArguments => {
            print_str(os, c"INLINED_EXTRA_ARGUMENTS".p());
        }
        FrameStateType::ConstructCreateStub => {
            print_str(os, c"CONSTRUCT_CREATE_STUB".p());
        }
        FrameStateType::ConstructInvokeStub => {
            print_str(os, c"CONSTRUCT_INVOKE_STUB".p());
        }
        FrameStateType::BuiltinContinuation => {
            print_str(os, c"BUILTIN_CONTINUATION_FRAME".p());
        }
        FrameStateType::WasmInlinedIntoJS => {
            print_str(os, c"WASM_INLINED_INTO_JS_FRAME".p());
        }
        FrameStateType::JSToWasmBuiltinContinuation => {
            print_str(os, c"JS_TO_WASM_BUILTIN_CONTINUATION_FRAME".p());
        }
        FrameStateType::LiftoffFunction => {
            print_str(os, c"LIFTOFF_FRAME".p());
        }
        FrameStateType::JavaScriptBuiltinContinuation => {
            print_str(os, c"JAVASCRIPT_BUILTIN_CONTINUATION_FRAME".p());
        }
        FrameStateType::JavaScriptBuiltinContinuationWithCatch => {
            print_str(os, c"JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME".p());
        }
    }
    os
}

pub unsafe fn print_frame_state_info(os: Ptr<ostream>, info: Ptr<FrameStateInfo>) -> Ptr<ostream> {
    print_output_frame_state_combine(
        print_str(
            print_bytecode_offset(print_str(print_frame_state_type(os, info.type_()), c", ".p()), info.bailout_id()),
            c", ".p(),
        ),
        Ptr::to(&mut info.state_combine()),
    );
    let mut shared_info = <DirectHandle<SharedFunctionInfo>>::new();
    if info.shared_info().to_handle_direct_handle(shared_info.p()) {
        print_brief(print_str(os, c", ".p()), Ptr::to(&mut Brief::new(shared_info.deref().base.base)));
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<FrameStateInfo>>: op_shl(os: Self, info: Ptr<FrameStateInfo>) -> Self = print_frame_state_info);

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
    jsgraph: Ptr<JSGraph>,
    frame_type: FrameStateType,
    name: Builtin,
    closure: Ptr<Node>,
    context: Ptr<Node>,
    parameters: Ptr<Ptr<Node>>,
    parameter_count: i32,
    outer_frame_state: Ptr<Node>,
    shared: Handle_2<SharedFunctionInfo>,
    signature: Ptr<CanonicalSig>,
) -> FrameState {
    let graph = jsgraph.graph();
    let common = jsgraph.common();
    let op_param = common.state_values(parameter_count, SparseInputMask::dense());
    let params_node = graph.new_node_with_input_count(op_param, parameter_count, parameters, false);
    let bailout_id = Builtins::GetContinuationBytecodeOffset(name);
    let state_info: Ptr<FrameStateFunctionInfo> = if !signature.is_null() {
        common.create_js_to_wasm_frame_state_function_info(frame_type, parameter_count as u16, 0, shared, signature)
    } else {
        common.create_frame_state_function_info(frame_type, parameter_count as u16, 0, 0, shared, Handle_2::new())
    };
    let op = common.frame_state(bailout_id, OutputFrameStateCombine::ignore(), state_info);
    FrameState::new(graph.new_node_untagged_t(
        op,
        params_node,
        jsgraph.empty_state_values(),
        jsgraph.empty_state_values(),
        context,
        closure,
        outer_frame_state,
    ))
}

pub unsafe fn create_stub_builtin_continuation_frame_state(
    jsgraph: Ptr<JSGraph>,
    name: Builtin,
    context: Ptr<Node>,
    parameters: Ptr<Ptr<Node>>,
    parameter_count: i32,
    outer_frame_state: Ptr<Node>,
    mode: ContinuationFrameStateMode,
    signature: Ptr<CanonicalSig>,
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
        jsgraph.undefined_constant().to_node_ptr(),
        context,
        parameters,
        parameter_count,
        outer_frame_state,
        Handle_2::new(),
        signature,
    )
}

pub unsafe fn create_js_wasm_call_builtin_continuation_frame_state(
    jsgraph: Ptr<JSGraph>,
    context: Ptr<Node>,
    outer_frame_state: Ptr<Node>,
    signature: Ptr<CanonicalSig>,
) -> FrameState {
    create_stub_builtin_continuation_frame_state(
        jsgraph,
        builtin::JSToWasmLazyDeoptContinuation,
        context,
        Ptr::null(),
        0,
        outer_frame_state,
        ContinuationFrameStateMode::LAZY,
        signature,
    )
}

pub unsafe fn create_java_script_builtin_continuation_frame_state(
    jsgraph: Ptr<JSGraph>,
    shared: SharedFunctionInfoRef,
    name: Builtin,
    target: Ptr<Node>,
    context: Ptr<Node>,
    stack_parameters: Ptr<Ptr<Node>>,
    stack_parameter_count: i32,
    outer_frame_state: Ptr<Node>,
    mode: ContinuationFrameStateMode,
) -> FrameState {
    // Depending on {mode}, final parameters are added by the deoptimizer
    // and aren't explicitly passed in the frame state.
    rt::dcheck!(
        Builtins::GetStackParameterCount(name)
            == stack_parameter_count.wrapping_add(deoptimizer_parameter_count_for(mode) as i32)
    );
    let argc = jsgraph.constant_no_hole(Builtins::GetStackParameterCount(name) as f64);
    let new_target = jsgraph.undefined_constant().to_node_ptr();
    let fixed_js_frame_register_parameters: i32 = 4;
    rt::dcheck!(
        Builtins::CallInterfaceDescriptorFor(name).get_register_parameter_count() == fixed_js_frame_register_parameters
    );
    rt::scoped!(
        vector<Ptr<Node>, allocator<Ptr<Node>>>,
        actual_parameters = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
    );
    actual_parameters.reserve(stack_parameter_count.wrapping_add(fixed_js_frame_register_parameters) as usize);
    // Stack parameters first. They must be first because the receiver is expected
    // to be the second value in the translation when creating stack crawls
    // (e.g. Error.stack) of optimized JavaScript frames.
    actual_parameters.reserve(stack_parameter_count as usize);
    for i in 0..stack_parameter_count {
        actual_parameters.push_back_copy(*stack_parameters.offset(i as isize));
    }
    // Register parameters follow stack parameters. The context will be added by
    // instruction selector during FrameState translation.
    actual_parameters.push_back_copy(target); // JAVA_SCRIPT_CALL_TARGET_REGISTER
    actual_parameters.push_back_copy(new_target); // JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER
    actual_parameters.push_back_copy(argc); // JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER
    // The dispatch handle isn't used by the continuation builtins.
    let handle = jsgraph.constant_no_hole(*INVALID_DISPATCH_HANDLE_STATIC.p().value() as f64);
    actual_parameters.push_back_copy(handle); // kJavaScriptDispatchHandleRegister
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
        actual_parameters.index_mut(0),
        actual_parameters.size() as i32,
        outer_frame_state,
        shared.object(),
        Ptr::null(),
    )
}

pub unsafe fn create_generic_lazy_deopt_continuation_frame_state(
    graph: Ptr<JSGraph>,
    shared: SharedFunctionInfoRef,
    target: Ptr<Node>,
    context: Ptr<Node>,
    receiver: Ptr<Node>,
    outer_frame_state: Ptr<Node>,
) -> FrameState {
    let mut stack_parameters: [Ptr<Node>; 1] = [receiver];
    let stack_parameter_count = arraysize_2!(stack_parameters);
    create_java_script_builtin_continuation_frame_state(
        graph,
        shared,
        builtin::GenericLazyDeoptContinuation,
        target,
        context,
        stack_parameters.p().cast(),
        stack_parameter_count,
        outer_frame_state,
        ContinuationFrameStateMode::LAZY,
    )
}

/// Creates GenericLazyDeoptContinuationFrameState if
/// --experimental-stack-trace-frames is enabled, returns outer_frame_state
/// otherwise.
pub unsafe fn create_inlined_api_function_frame_state(
    graph: Ptr<JSGraph>,
    shared: SharedFunctionInfoRef,
    target: Ptr<Node>,
    context: Ptr<Node>,
    receiver: Ptr<Node>,
    outer_frame_state: Ptr<Node>,
) -> Ptr<Node> {
    outer_frame_state
}

/// Creates a FrameState otherwise identical to `frame_state` except the
/// OutputFrameStateCombine is changed.
pub unsafe fn clone_frame_state(
    jsgraph: Ptr<JSGraph>,
    frame_state: FrameState,
    changed_state_combine: OutputFrameStateCombine,
) -> FrameState {
    let graph = jsgraph.graph();
    let common = jsgraph.common();
    rt::dcheck!(IrOpcodeValue::FrameState as i32 == frame_state.base.base.arrow().op().opcode() as i32);
    let op = common.frame_state(
        frame_state.frame_state_info().bailout_id(),
        changed_state_combine,
        frame_state.frame_state_info().function_info(),
    );
    FrameState::new(graph.new_node_with_6_nodes(
        op,
        frame_state.parameters(),
        frame_state.locals(),
        frame_state.stack(),
        frame_state.context(),
        frame_state.function(),
        frame_state.outer_frame_state(),
    ))
}
