// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/linkage.cc, src/compiler/linkage.h

use std::marker::PhantomData;
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::vector::vector;
use crate::src::base::flags::{Flags, bitand_2, bitand_4};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::codegen::interface_descriptors::{CallInterfaceDescriptor, StackArgumentOrder};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, can_be_tagged_pointer, is_floating_point};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register::add_argument_padding_slots;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{LocationSignature, MachineSignature, SignatureBuilder};
use crate::src::codegen::x64::register_x64::{
    CONTEXT_REGISTER, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER, JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER,
    JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER, JS_FUNCTION_REGISTER, RETURN_REGISTER0, RETURN_REGISTER1, RETURN_REGISTER2,
    RUNTIME_CALL_ARG_COUNT_REGISTER, RUNTIME_CALL_FUNCTION_REGISTER, Register, WASM_IMPLICIT_ARG_REGISTER, XMMRegister,
};
use crate::src::common::globals::{
    INVALID_WASM_SIGNATURE_HASH, JS_CALL_CLOSURE_PARAMETER_INDEX, MAX_INT, StubCallMode, kDontAdaptArgumentsSentinel,
};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::wasm_compiler_definitions::build_locations;
use crate::src::execution::encoded_c_signature::EncodedCSignature;
use crate::src::execution::frame_constants::{
    CWasmEntryFrameConstants, CommonFrameConstants, StandardFrameConstants, TypedFrameConstants,
    WasmExitFrameConstants, WasmFrameConstants,
};
use crate::src::objects::code_kind::CodeKind;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::sandbox::code_entrypoint_tag::{
    BYTECODE_HANDLER_ENTRYPOINT_TAG, CODE_ENTRYPOINT_TAG_SHIFT, C_ENTRY_ENTRYPOINT_TAG, CodeEntrypointTag,
    INVALID_ENTRYPOINT_TAG, JS_ENTRYPOINT_TAG,
};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::builtins::builtins_utils::BuiltinArguments, src::codegen::register::should_pad_arguments};

pub const NO_CALLEE_SAVED: RegListBase<Register> = RegListBase::<Register> { regs: 0, _of: PhantomData };

pub const NO_CALLEE_SAVED_FP: RegListBase<XMMRegister> = RegListBase::<XMMRegister> { regs: 0, _of: PhantomData };

/// Describes a call to various parts of the compiler. Every call has the notion
/// of a "target", which is the first input to the call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallDescriptor {
    pub kind: CallDescriptorKind,
    pub tag: CodeEntrypointTag,
    pub target_type: MachineType,
    pub target_loc: LinkageLocation,
    pub location_sig: Ptr<LocationSignature>,
    pub param_slot_count: usize,
    pub return_slot_count: usize,
    pub expected_parameter_count: u16,
    pub properties: Flags<OperatorProperty, u8>,
    pub callee_saved_registers: RegListBase<Register>,
    pub callee_saved_fp_registers: RegListBase<XMMRegister>,
    /// Non-zero value means restricting the set of allocatable registers for
    /// register allocator to use.
    pub allocatable_registers: RegListBase<Register>,
    pub flags: Flags<CallDescriptorFlag, u32>,
    pub debug_name: Ptr<i8>,
    pub signature_hash: usize,
    /// If this is a descriptor for a call to a runtime function,
    /// {runtime_function_id} will contain the corresponding ID.
    pub runtime_function_id: optional_2<FunctionId>,
    pub gp_param_count: optional_2<usize>,
    pub fp_param_count: optional_2<usize>,
}

/// Describes the kind of this call, which determines the target.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallDescriptorKind {
    /// target is a Code object
    CallCodeObject,
    /// target is a JSFunction object
    CallJSFunction,
    /// target is a machine pointer
    CallAddress,
    /// target is a Wasm C API function
    CallWasmCapiFunction,
    /// target is a wasm function
    CallWasmFunction,
    /// target is a wasm function that will be called
    /// indirectly
    CallWasmFunctionIndirect,
    /// target is a wasm import wrapper
    CallWasmImportWrapper,
    /// target is a wasm continuation
    ResumeWasmContinuation,
    /// target is a builtin pointer
    CallBuiltinPointer,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallDescriptorFlag {
    NoFlags = 0,
    NeedsFrameState = 1 << 0,
    HasExceptionHandler = 1 << 1,
    /// Causes the code generator to initialize the root register.
    InitializeRootRegister = 1 << 2,
    /// Does not ever try to allocate space on our heap.
    NoAllocate = 1 << 3,
    /// Use the JAVA_SCRIPT_CALL_CODE_START_REGISTER (fixed) register for the
    /// indirect target address when calling.
    FixedTargetRegister = 1 << 4,
    CallerSavedRegisters = 1 << 5,
    /// The CallerSavedFPRegisters only matters (and set) when the more general
    /// flag for CallerSavedRegisters above is also set.
    CallerSavedFPRegisters = 1 << 6,
    /// Tail calls for tier up are special (in fact they are different enough
    /// from normal tail calls to warrant a dedicated opcode; but they also have
    /// enough similar aspects that reusing the tail_call opcode is pragmatic).
    /// Specifically:
    ///
    /// 1. Caller and callee are both JS-linkage Code objects.
    /// 2. JS runtime arguments are passed unchanged from caller to callee.
    /// 3. JS runtime arguments are not attached as inputs to the TailCall node.
    /// 4. Prior to the tail call, frame and register state is torn down to just
    ///    before the caller frame was constructed.
    /// 5. Unlike normal tail calls, inlined arguments frames (if present) are
    ///    *not* torn down.
    ///
    /// In other words, behavior is identical to a jmp instruction prior caller
    /// frame construction.
    IsTailCallForTierUp = 1 << 7,
    /// AIX has a function descriptor by default but it can be disabled for a
    /// certain CFunction call (only used for Kind::CallAddress).
    NoFunctionDescriptor = 1 << 8,
}

impl CallDescriptorFlag {
    /// Repurpose this bit during instruction selection. Signal the presence of
    /// an effect handler to code generation.
    pub const HAS_EFFECT_HANDLER: Self = Self::NoAllocate;
}

impl CallDescriptor {
    #[inline]
    pub unsafe fn construct(
        &self,
        kind: CallDescriptorKind,
        tag: CodeEntrypointTag,
        target_type: MachineType,
        target_loc: LinkageLocation,
        location_sig: Ptr<LocationSignature>,
        param_slot_count: usize,
        properties: Flags<OperatorProperty, u8>,
        callee_saved_registers: RegListBase<Register>,
        callee_saved_fp_registers: RegListBase<XMMRegister>,
        flags: Flags<CallDescriptorFlag, u32>,
        debug_name: Ptr<i8>,
        allocatable_registers: RegListBase<Register>,
        return_slot_count: usize,
        signature_hash: usize,
        expected_parameter_count: u16,
    ) {
        self.m().kind = kind;
        self.m().tag = tag;
        self.m().target_type = target_type;
        self.m().target_loc = target_loc;
        self.m().location_sig = location_sig;
        self.m().param_slot_count = param_slot_count;
        self.m().return_slot_count = return_slot_count;
        self.m().expected_parameter_count = expected_parameter_count;
        self.m().properties = properties;
        self.m().callee_saved_registers = callee_saved_registers;
        self.m().callee_saved_fp_registers = callee_saved_fp_registers;
        self.m().allocatable_registers = allocatable_registers;
        self.m().flags = flags;
        self.m().debug_name = debug_name;
        self.m().signature_hash = signature_hash;
        self.m().runtime_function_id = optional_2::<FunctionId>::new();
        self.m().gp_param_count = optional_2::<usize>::new();
        self.m().fp_param_count = optional_2::<usize>::new();
        if matches!(kind, CallDescriptorKind::CallWasmFunctionIndirect) {
            let _cmp = signature_hash != INVALID_WASM_SIGNATURE_HASH;
            rt::check!(_cmp, v8_fatal, c"signature_hash != kInvalidWasmSignatureHash");
        }
    }

    /// Returns the kind of this call.
    #[inline]
    pub unsafe fn kind(&self) -> CallDescriptorKind { self.kind }

    /// Returns the entrypoint tag for this call.
    #[inline]
    pub unsafe fn tag(&self) -> CodeEntrypointTag { self.tag }

    /// Returns the entrypoint tag for this call, shifted to the right by
    /// CODE_ENTRYPOINT_TAG_SHIFT so that it fits into a 32-bit immediate.
    #[inline]
    pub unsafe fn shifted_tag(&self) -> u32 {
        const { assert!(CODE_ENTRYPOINT_TAG_SHIFT >= 32) };
        (self.tag >> CODE_ENTRYPOINT_TAG_SHIFT) as u32
    }

    /// Returns {true} if this descriptor is a call to a Code object.
    #[inline]
    pub unsafe fn is_code_object_call(&self) -> bool { matches!(self.kind, CallDescriptorKind::CallCodeObject) }

    /// Returns {true} if this descriptor is a call to a C function.
    #[inline]
    pub unsafe fn is_c_function_call(&self) -> bool { matches!(self.kind, CallDescriptorKind::CallAddress) }

    /// Returns {true} if this descriptor is a call to a JSFunction.
    #[inline]
    pub unsafe fn is_js_function_call(&self) -> bool { matches!(self.kind, CallDescriptorKind::CallJSFunction) }

    /// Returns {true} if this descriptor is a direct call to a WebAssembly
    /// function.
    #[inline]
    pub unsafe fn is_direct_wasm_function_call(&self) -> bool {
        matches!(self.kind, CallDescriptorKind::CallWasmFunction)
    }

    /// Returns {true} if this descriptor is a indirect call to a WebAssembly
    /// function.
    #[inline]
    pub unsafe fn is_indirect_wasm_function_call(&self) -> bool {
        matches!(self.kind, CallDescriptorKind::CallWasmFunctionIndirect)
    }

    /// Returns {true} if this descriptor is either a direct or an indirect call to
    /// a WebAssembly function.
    #[inline]
    pub unsafe fn is_any_wasm_function_call(&self) -> bool {
        self.is_direct_wasm_function_call() || self.is_indirect_wasm_function_call()
    }

    /// Returns {true} if this descriptor is a call to a WebAssembly function.
    #[inline]
    pub unsafe fn is_wasm_import_wrapper(&self) -> bool {
        matches!(self.kind, CallDescriptorKind::CallWasmImportWrapper)
    }

    /// Returns {true} if this descriptor is a call to a Wasm C API function.
    #[inline]
    pub unsafe fn is_wasm_capi_function(&self) -> bool { matches!(self.kind, CallDescriptorKind::CallWasmCapiFunction) }

    #[inline]
    pub unsafe fn is_builtin_pointer_call(&self) -> bool { matches!(self.kind, CallDescriptorKind::CallBuiltinPointer) }

    #[inline]
    pub unsafe fn requires_frame_as_incoming(&self) -> bool {
        if self.is_c_function_call() || self.is_js_function_call() {
            return true;
        }
        if self.is_any_wasm_function_call() {
            return true;
        }
        if self.callee_saved_registers().ne(NO_CALLEE_SAVED) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn requires_entrypoint_tag_for_call(&self) -> bool { self.is_code_object_call() }

    /// The number of return values from this call.
    #[inline]
    pub unsafe fn return_count(&self) -> usize { self.location_sig.return_count() }

    /// The number of C parameters to this call. The following invariant
    /// should hold true:
    /// parameter_count() == gp_parameter_count() + fp_parameter_count()
    #[inline]
    pub unsafe fn parameter_count(&self) -> usize { self.location_sig.parameter_count() }

    /// The number of general purpose C parameters to this call.
    #[inline]
    pub unsafe fn gp_parameter_count(&self) -> usize {
        if !self.gp_param_count.to_bool() {
            self.compute_param_counts();
        }
        *self.gp_param_count.value_mut()
    }

    /// The number of floating point C parameters to this call.
    #[inline]
    pub unsafe fn fp_parameter_count(&self) -> usize {
        if !self.fp_param_count.to_bool() {
            self.compute_param_counts();
        }
        *self.fp_param_count.value_mut()
    }

    /// The number of stack parameter slots to the call.
    #[inline]
    pub unsafe fn parameter_slot_count(&self) -> usize { self.param_slot_count }

    /// The number of stack return value slots from the call.
    #[inline]
    pub unsafe fn return_slot_count(&self) -> usize { self.return_slot_count }

    /// The expected formal parameter count of the target JSFunction. It's used
    /// for ensuring that potentially adapted number of arguments pushed on the
    /// stack matches the target function's parameter count read from the dispatch
    /// table entry (V8 sandbox only).
    #[inline]
    // DCHECK(is_js_function_call());
    pub unsafe fn expected_parameter_count(&self) -> u16 { self.expected_parameter_count }

    /// The number of parameters to the JS function call.
    #[inline]
    // DCHECK(is_js_function_call());
    pub unsafe fn js_parameter_count(&self) -> usize { self.param_slot_count }

    /// The total number of inputs to this call, which includes the target,
    /// receiver, context, etc.
    /// TODO(titzer): this should input the framestate input too.
    #[inline]
    pub unsafe fn input_count(&self) -> usize { 1usize.wrapping_add(self.location_sig.parameter_count()) }

    #[inline]
    pub unsafe fn frame_state_count(&self) -> usize { (if self.needs_frame_state() { 1i32 } else { 0i32 }) as usize }

    #[inline]
    pub unsafe fn flags(&self) -> Flags<CallDescriptorFlag, u32> { self.flags }

    #[inline]
    pub unsafe fn needs_frame_state(&self) -> bool {
        bitand_4(self.flags(), CallDescriptorFlag::NeedsFrameState).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn initialize_root_register(&self) -> bool {
        bitand_4(self.flags(), CallDescriptorFlag::InitializeRootRegister).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn needs_caller_saved_registers(&self) -> bool {
        bitand_4(self.flags(), CallDescriptorFlag::CallerSavedRegisters).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn needs_caller_saved_fp_registers(&self) -> bool {
        bitand_4(self.flags(), CallDescriptorFlag::CallerSavedFPRegisters).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn is_tail_call_for_tier_up(&self) -> bool {
        bitand_4(self.flags(), CallDescriptorFlag::IsTailCallForTierUp).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn get_return_location(&self, index: usize) -> LinkageLocation { self.location_sig.get_return(index) }

    #[inline]
    pub unsafe fn get_input_location(&self, index: usize) -> LinkageLocation {
        if index == 0 {
            return self.target_loc;
        }
        self.location_sig.get_param(index - 1)
    }

    #[inline]
    pub unsafe fn get_return_type(&self, index: usize) -> MachineType { self.location_sig.get_return(index).get_type() }

    #[inline]
    pub unsafe fn get_input_type(&self, index: usize) -> MachineType {
        if index == 0 {
            return self.target_type;
        }
        self.location_sig.get_param(index - 1).get_type()
    }

    #[inline]
    pub unsafe fn get_parameter_type(&self, index: usize) -> MachineType {
        self.location_sig.get_param(index).get_type()
    }

    /// Operator properties describe how this call can be optimized, if at all.
    #[inline]
    pub unsafe fn properties(&self) -> Flags<OperatorProperty, u8> { self.properties }

    /// Get the callee-saved registers, if any, across this call.
    #[inline]
    pub unsafe fn callee_saved_registers(&self) -> RegListBase<Register> { self.callee_saved_registers }

    /// Get the callee-saved FP registers, if any, across this call.
    #[inline]
    pub unsafe fn callee_saved_fp_registers(&self) -> RegListBase<XMMRegister> { self.callee_saved_fp_registers }

    #[inline]
    pub unsafe fn debug_name(&self) -> Ptr<i8> { self.debug_name }

    #[inline]
    pub unsafe fn allocatable_registers(&self) -> RegListBase<Register> { self.allocatable_registers }

    #[inline]
    pub unsafe fn has_restricted_allocatable_registers(&self) -> bool { !self.allocatable_registers.is_empty() }

    #[inline]
    pub unsafe fn runtime_function_id(&self) -> optional_2<FunctionId> { self.runtime_function_id }
}

#[inline]
pub unsafe fn bitnot(val: CallDescriptorFlag) -> Flags<CallDescriptorFlag, u32> {
    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(val).bitnot()
}

/// Defines the linkage for a compilation, including the calling conventions
/// for incoming parameters and return value(s) as well as the outgoing calling
/// convention for any kind of call. Linkage is generally architecture-specific.
///
/// Can be used to translate {arg_index} (i.e. index of the call node input) as
/// well as {param_index} (i.e. as stored in parameter nodes) into an operator
/// representing the architecture-specific location. The following call node
/// layouts are supported (where {n} is the number of value inputs):
///
///                        #0          #1     #2     [...]             #n
/// Call[CodeStub]         code,       arg 1, arg 2, [...],            context
/// Call[JSFunction]       function,   rcvr,  arg 1, [...], new, #arg, context
/// Call[Runtime]          c_entry,     arg 1, arg 2, [...], fun, #arg, context
/// Call[BytecodeDispatch] address,    arg 1, arg 2, [...]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Linkage {
    pub incoming: Ptr<CallDescriptor>,
}
const _: () = assert!(Linkage::JS_CALL_CLOSURE_PARAM_INDEX == -1);

impl Linkage {
    #[inline]
    pub unsafe fn new(incoming: Ptr<CallDescriptor>) -> Self { Self { incoming } }

    /// The call descriptor for this compilation unit describes the locations
    /// of incoming parameters and the outgoing return value(s).
    #[inline]
    pub unsafe fn get_incoming_descriptor(&self) -> Ptr<CallDescriptor> { self.incoming }

    #[inline]
    pub unsafe fn get_js_call_descriptor(
        zone: Ptr<Zone>,
        is_osr: bool,
        js_parameter_count: i32,
        flags: Flags<CallDescriptorFlag, u32>,
        properties: Flags<OperatorProperty, u8>,
    ) -> Ptr<CallDescriptor> {
        Self::get_js_call_descriptor_u16(zone, is_osr, js_parameter_count, js_parameter_count as u16, flags, properties)
    }

    /// Get the location of an (incoming) parameter to this function.
    #[inline]
    pub unsafe fn get_parameter_location(&self, index: i32) -> LinkageLocation {
        // + 1 to skip target.
        self.incoming.get_input_location(index.wrapping_add(1) as usize)
    }

    /// Get the machine type of an (incoming) parameter to this function.
    #[inline]
    pub unsafe fn get_parameter_type(&self, index: i32) -> MachineType {
        // + 1 to skip target.
        self.incoming.get_input_type(index.wrapping_add(1) as usize)
    }

    /// Get the location where this function should place its return value.
    #[inline]
    pub unsafe fn get_return_location(&self, index: usize) -> LinkageLocation {
        self.incoming.get_return_location(index)
    }

    /// Get the machine type of this function's return value.
    #[inline]
    pub unsafe fn get_return_type(&self, index: usize) -> MachineType { self.incoming.get_return_type(index) }

    /// A special {Parameter} index for JSCalls that represents the new target.
    #[inline]
    pub unsafe fn get_js_call_new_target_param_index(parameter_count: i32) -> i32 { parameter_count }

    /// A special {Parameter} index for JSCalls that represents the argument count.
    #[inline]
    pub unsafe fn get_js_call_arg_count_param_index(parameter_count: i32) -> i32 {
        Self::get_js_call_new_target_param_index(parameter_count).wrapping_add(1)
    }

    /// A special {Parameter} index for JSCalls that represents the dispatch
    /// handle.
    #[inline]
    pub unsafe fn get_js_call_dispatch_handle_param_index(parameter_count: i32) -> i32 {
        Self::get_js_call_arg_count_param_index(parameter_count).wrapping_add(1)
    }

    /// A special {Parameter} index for JSCalls that represents the context.
    #[inline]
    pub unsafe fn get_js_call_context_param_index(parameter_count: i32) -> i32 {
        Self::get_js_call_dispatch_handle_param_index(parameter_count).wrapping_add(1)
    }

    /// A special {Parameter} index for JSCalls that represents the closure.
    pub const JS_CALL_CLOSURE_PARAM_INDEX: i32 = JS_CALL_CLOSURE_PARAMETER_INDEX;

    /// A special {osr_value} index to indicate the context spill slot.
    pub const OSR_CONTEXT_SPILL_SLOT_INDEX: i32 = -1;

    /// A special {osr_value} index to indicate the accumulator register.
    pub const OSR_ACCUMULATOR_REGISTER_INDEX: i32 = -1;
}

/// Offsets from callee to caller frame, in slots.
pub const FIRST_CALLER_SLOT_OFFSET: i32 = 1;

pub const NO_CALLER_SLOT_OFFSET: i32 = 0;

#[inline]
pub unsafe fn regloc(reg: Register, type_: MachineType) -> LinkageLocation {
    LinkageLocation::for_register(reg.code() as i32, type_)
}

#[inline]
pub unsafe fn regloc_xmm_register(reg: XMMRegister, type_: MachineType) -> LinkageLocation {
    LinkageLocation::for_register(reg.code() as i32, type_)
}

pub unsafe fn print_call_descriptor_kind(os: Ptr<ostream>, k: Ptr<CallDescriptorKind>) -> Ptr<ostream> {
    match *k {
        CallDescriptorKind::CallCodeObject => {
            print_str(os, c"Code".p());
        }
        CallDescriptorKind::CallJSFunction => {
            print_str(os, c"JS".p());
        }
        CallDescriptorKind::CallAddress => {
            print_str(os, c"Addr".p());
        }
        CallDescriptorKind::CallWasmCapiFunction => {
            print_str(os, c"WasmExit".p());
        }
        CallDescriptorKind::CallWasmFunction => {
            print_str(os, c"WasmFunction".p());
        }
        CallDescriptorKind::CallWasmFunctionIndirect => {
            print_str(os, c"WasmFunctionIndirect".p());
        }
        CallDescriptorKind::CallWasmImportWrapper => {
            print_str(os, c"WasmImportWrapper".p());
        }
        CallDescriptorKind::ResumeWasmContinuation => {
            print_str(os, c"WasmResumeContinuation".p());
        }
        CallDescriptorKind::CallBuiltinPointer => {
            print_str(os, c"BuiltinPointer".p());
        }
    }
    os
}

pub unsafe fn print_call_descriptor(os: Ptr<ostream>, d: Ptr<CallDescriptor>) -> Ptr<ostream> {
    // TODO(svenpanne) Output properties etc. and be less cryptic.
    print_str(
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(print_call_descriptor_kind(os, Ptr::to(&mut d.kind())), c":".p()),
                        d.debug_name(),
                    ),
                    c":r".p(),
                )
                .shl_usize(d.return_count()),
                c"s".p(),
            )
            .shl_usize(d.parameter_slot_count()),
            c"i".p(),
        )
        .shl_usize(d.input_count()),
        c"f".p(),
    )
    .shl_usize(d.frame_state_count())
}

impl CallDescriptor {
    pub unsafe fn get_machine_signature(&self, zone: Ptr<Zone>) -> Ptr<MachineSignature> {
        let param_count = self.parameter_count();
        let return_count = self.return_count();
        let types = zone.allocate_array::<MachineType>(param_count.wrapping_add(return_count));
        let mut current: i32 = 0;
        for i in 0..return_count {
            *types.offset(current as isize).m() = self.get_return_type(i);
            current = current.wrapping_add(1);
        }
        for i in 0..param_count {
            *types.offset(current as isize).m() = self.get_parameter_type(i);
            current = current.wrapping_add(1);
        }
        zone.make(MachineSignature::new(return_count, param_count, types))
    }

    /// Difference between the number of parameter slots of *this* and
    /// *tail_caller* (callee minus caller).
    pub unsafe fn get_stack_parameter_delta(&self, tail_caller: Ptr<Self>) -> i32 {
        // In the is_tail_call_for_tier_up case, the callee has
        // identical linkage and runtime arguments to the caller, thus the stack
        // parameter delta is 0. We don't explicitly pass the runtime arguments as
        // inputs to the tail_call node, since they already exist on the stack.
        if self.is_tail_call_for_tier_up() {
            return 0;
        }
        // Add padding if necessary before computing the stack parameter delta.
        let callee_slots_above_sp = add_argument_padding_slots(self.get_offset_to_returns());
        let tail_caller_slots_above_sp = add_argument_padding_slots(tail_caller.get_offset_to_returns());
        let stack_param_delta = callee_slots_above_sp.wrapping_sub(tail_caller_slots_above_sp);
        rt::dcheck!(!should_pad_arguments(stack_param_delta));
        stack_param_delta
    }

    /// Returns the offset to the area below the parameter slots on the stack,
    /// relative to callee slot 0, the return address. If there are no parameter
    /// slots, returns +1.
    pub unsafe fn get_offset_to_first_unused_stack_slot(&self) -> i32 {
        let mut offset = FIRST_CALLER_SLOT_OFFSET;
        let mut i: usize = 0;
        while i < self.input_count() {
            let operand = self.get_input_location(i);
            if !operand.is_register() {
                rt::dcheck!(operand.is_caller_frame_slot());
                let slot_offset = operand.get_location().wrapping_neg();
                offset = offset.max(slot_offset.wrapping_add(operand.get_size_in_pointers()));
            }
            i += 1;
        }
        offset
    }

    /// Returns the offset to the area above the return slots on the stack,
    /// relative to callee slot 0, the return address. If there are no return
    /// slots, returns the offset to the lowest slot of the parameter area.
    /// If there are no parameter slots, returns 0.
    pub unsafe fn get_offset_to_returns(&self) -> i32 {
        // Find the return slot with the least offset relative to the callee.
        let mut offset = NO_CALLER_SLOT_OFFSET;
        let mut i: usize = 0;
        while i < self.return_count() {
            let operand = self.get_return_location(i);
            if !operand.is_register() {
                rt::dcheck!(operand.is_caller_frame_slot());
                let slot_offset = operand.get_location().wrapping_neg();
                offset = offset.min(slot_offset);
            }
            i += 1;
        }
        // If there was a return slot, return the offset minus 1 slot.
        if offset != NO_CALLER_SLOT_OFFSET {
            return offset.wrapping_sub(1);
        }
        // Otherwise, return the first slot after the parameters area, including
        // optional padding slots.
        let last_argument_slot = self.get_offset_to_first_unused_stack_slot().wrapping_sub(1);
        offset = add_argument_padding_slots(last_argument_slot);
        rt::dcheck!(!(offset == 0) || self.parameter_slot_count() == 0);
        offset
    }

    /// Returns two 16-bit numbers packed together: (first slot << 16) | num_slots.
    pub unsafe fn get_tagged_parameter_slots(&self) -> u32 {
        let mut count: u32 = 0;
        let mut untagged_count: u32 = 0;
        let mut first_offset = MAX_INT as u32;
        let mut i: usize = 0;
        while i < self.input_count() {
            let operand = self.get_input_location(i);
            if !operand.is_register() {
                if operand.get_type().IsTagged() {
                    count = count.wrapping_add(1);
                    // Caller frame slots have negative indices and start at -1. Flip it
                    // back to a positive offset (to be added to the frame's SP to find the
                    // slot).
                    let slot_offset = operand.get_location().wrapping_neg().wrapping_sub(1);
                    rt::dcheck!(slot_offset >= 0);
                    first_offset = first_offset.min(slot_offset as u32);
                } else {
                    untagged_count = untagged_count.wrapping_add(operand.get_size_in_pointers() as u32);
                }
            }
            i += 1;
        }
        if count == 0 {
            // If we don't have any tagged parameter slots, still initialize the offset
            // to point past the untagged parameter slots, so that
            // offset + count == stack slot count.
            first_offset = untagged_count;
        }
        rt::dcheck!(first_offset != MAX_INT as u32);
        (first_offset << 16) | (count & 0xFFFF)
    }

    pub unsafe fn can_tail_call(&self, callee: Ptr<Self>) -> bool {
        if self.return_count() != callee.return_count() {
            return false;
        }
        let stack_returns_delta = self.get_offset_to_returns().wrapping_sub(callee.get_offset_to_returns());
        let mut i: usize = 0;
        while i < self.return_count() {
            if self.get_return_location(i).is_caller_frame_slot()
                && callee.get_return_location(i).is_caller_frame_slot()
            {
                if self.get_return_location(i).as_caller_frame_slot().wrapping_add(stack_returns_delta)
                    != callee.get_return_location(i).as_caller_frame_slot()
                {
                    return false;
                }
            } else if !LinkageLocation::is_same_location(
                Ptr::to(&mut self.get_return_location(i)),
                Ptr::to(&mut callee.get_return_location(i)),
            ) {
                return false;
            }
            i += 1;
        }
        true
    }

    /// TODO(jkummerow, sigurds): Arguably frame size calculation should be
    /// keyed on code/frame type, not on CallDescriptor kind. Think about a
    /// good way to organize this logic.
    pub unsafe fn calculate_fixed_frame_size(&self, code_kind: CodeKind) -> i32 {
        match self.kind {
            CallDescriptorKind::CallJSFunction => StandardFrameConstants::FIXED_SLOT_COUNT,
            CallDescriptorKind::CallAddress => {
                if matches!(code_kind, CodeKind::C_WASM_ENTRY) {
                    return CWasmEntryFrameConstants::FIXED_SLOT_COUNT;
                }
                CommonFrameConstants::FIXED_SLOT_COUNT_ABOVE_FP + CommonFrameConstants::CP_SLOT_COUNT
            }
            CallDescriptorKind::CallCodeObject | CallDescriptorKind::CallBuiltinPointer => {
                TypedFrameConstants::FIXED_SLOT_COUNT
            }
            CallDescriptorKind::CallWasmFunction
            | CallDescriptorKind::CallWasmFunctionIndirect
            | CallDescriptorKind::CallWasmImportWrapper => WasmFrameConstants::FIXED_SLOT_COUNT,
            CallDescriptorKind::ResumeWasmContinuation => TypedFrameConstants::FIXED_SLOT_COUNT,
            CallDescriptorKind::CallWasmCapiFunction => WasmExitFrameConstants::FIXED_SLOT_COUNT,
        }
    }

    // DCHECK_EQ(kind, CallWasmFunctionIndirect);
    pub unsafe fn signature_hash(&self) -> usize { self.signature_hash }

    pub unsafe fn to_encoded_c_signature(&self) -> EncodedCSignature {
        let parameter_count = self.parameter_count() as i32;
        let sig = EncodedCSignature::new(parameter_count);
        let _cmp = parameter_count < EncodedCSignature::INVALID_PARAM_COUNT;
        rt::check!(_cmp, v8_fatal, c"parameter_count < EncodedCSignature::kInvalidParamCount");
        for i in 0..parameter_count {
            if is_floating_point(self.get_parameter_type(i as usize).representation()) {
                sig.set_float(i);
            }
        }
        if self.return_count() > 0 {
            rt::dcheck!(1 == self.return_count());
            if is_floating_point(self.get_return_type(0).representation()) {
                if matches!(self.get_return_type(0).representation(), MachineRepresentation::Float64) {
                    sig.set_return_float64();
                } else {
                    sig.set_return_float32();
                }
            }
        }
        sig
    }

    pub unsafe fn compute_param_counts(&self) {
        self.gp_param_count.assign_value(0);
        self.fp_param_count.assign_value(0);
        let mut i: usize = 0;
        while i < self.parameter_count() {
            if is_floating_point(self.get_parameter_type(i).representation()) {
                let p = self.fp_param_count.value_mut();
                *p.m() = (*p).wrapping_add(1);
            } else {
                let p = self.gp_param_count.value_mut();
                *p.m() = (*p).wrapping_add(1);
            }
            i += 1;
        }
    }
}

pub unsafe fn replace_type_in_call_descriptor_with(
    zone: Ptr<Zone>,
    call_descriptor: Ptr<CallDescriptor>,
    num_replacements: usize,
    from: MachineType,
    to: MachineType,
) -> Ptr<CallDescriptor> {
    // The last parameter may be the special callable parameter. In that case we
    // have to preserve it as the last parameter, i.e. we allocate it in the new
    // location signature again in the same register.
    let extra_callable_param = call_descriptor
        .get_input_location(call_descriptor.input_count().wrapping_sub(1))
        .eq(LinkageLocation::for_register(JS_FUNCTION_REGISTER.code() as i32, MachineType::TaggedPointer()));
    let mut return_count = call_descriptor.return_count();
    // To recover the function parameter count, disregard the instance parameter,
    // and the extra callable parameter if present.
    let mut parameter_count =
        call_descriptor.parameter_count().wrapping_sub(if extra_callable_param { 2i32 } else { 1i32 } as usize);
    // Precompute if the descriptor contains {from}.
    let mut needs_change = false;
    let mut i: usize = 0;
    while !needs_change && i < return_count {
        needs_change = call_descriptor.get_return_type(i).eq(from);
        i += 1;
    }
    let mut i: usize = 1;
    while !needs_change && i < parameter_count.wrapping_add(1) {
        needs_change = call_descriptor.get_parameter_type(i).eq(from);
        i += 1;
    }
    if !needs_change {
        return call_descriptor;
    }
    rt::scoped!(vector<MachineType, allocator<MachineType>>, reps = vector::<MachineType, allocator<MachineType>>::new());
    let mut i: usize = 0;
    let limit = return_count;
    while i < limit {
        let initial_type = call_descriptor.get_return_type(i);
        if initial_type.eq(from) {
            for _ in 0..num_replacements {
                reps.push_back_copy(to);
            }
            return_count = return_count.wrapping_add(num_replacements.wrapping_sub(1));
        } else {
            reps.push_back_copy(initial_type);
        }
        i += 1;
    }
    // Disregard the instance (first) parameter.
    let mut i: usize = 1;
    let limit = parameter_count.wrapping_add(1);
    while i < limit {
        let initial_type = call_descriptor.get_parameter_type(i);
        if initial_type.eq(from) {
            for _ in 0..num_replacements {
                reps.push_back_copy(to);
            }
            parameter_count = parameter_count.wrapping_add(num_replacements.wrapping_sub(1));
        } else {
            reps.push_back_copy(initial_type);
        }
        i += 1;
    }
    let mut sig = MachineSignature::new(return_count, parameter_count, reps.data_mut());
    let mut parameter_slots: i32 = 0;
    let mut return_slots: i32 = 0;
    let location_sig = build_locations(zone, sig.p(), extra_callable_param, parameter_slots.p(), return_slots.p());
    // --
    // kind
    // tag
    // target MachineType
    // target location
    // location_sig
    // parameter slot count
    // properties
    // callee-saved registers
    // callee-saved fp regs
    // flags
    // debug name
    // allocatable registers
    // return slot count
    // signature hash
    let a = call_descriptor.kind();
    let a_2 = call_descriptor.tag();
    let a_3 = call_descriptor.get_input_type(0);
    let a_4 = call_descriptor.get_input_location(0);
    let a_5 = call_descriptor.properties();
    let a_6 = call_descriptor.callee_saved_registers();
    let a_7 = call_descriptor.callee_saved_fp_registers();
    let a_8 = call_descriptor.flags();
    let a_9 = call_descriptor.debug_name();
    let a_10 = call_descriptor.allocatable_registers();
    let a_11 = if call_descriptor.is_indirect_wasm_function_call() {
        call_descriptor.signature_hash()
    } else {
        INVALID_WASM_SIGNATURE_HASH
    };
    zone.make_call_descriptor(
        a,
        a_2,
        a_3,
        a_4,
        location_sig,
        parameter_slots as usize,
        a_5,
        a_6,
        a_7,
        a_8,
        a_9,
        a_10,
        return_slots as usize,
        a_11,
        kDontAdaptArgumentsSentinel,
    )
}

pub unsafe fn get_i32_wasm_call_descriptor(
    zone: Ptr<Zone>,
    call_descriptor: Ptr<CallDescriptor>,
) -> Ptr<CallDescriptor> {
    replace_type_in_call_descriptor_with(zone, call_descriptor, 2, MachineType::Int64(), MachineType::Int32())
}

impl Linkage {
    pub unsafe fn compute_incoming(zone: Ptr<Zone>, info: Ptr<OptimizedCompilationInfo>) -> Ptr<CallDescriptor> {
        rt::dcheck!(info.is_optimizing() || info.is_wasm());
        if !info.closure().base.is_null() {
            // If we are compiling a JS function, use a JS call descriptor,
            // plus the receiver.
            rt::dcheck!(info.has_bytecode_array());
            // DCHECK_EQ(info->closure() ->shared() ->internal_formal_parameter_count_with_receiver(),
            //     info->bytecode_array()->parameter_count());
            return Self::get_js_call_descriptor(
                zone,
                info.is_osr(),
                info.bytecode_array().parameter_count() as i32,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            );
        }
        // TODO(titzer): ?
        Ptr::null()
    }

    pub unsafe fn needs_frame_state_input(function: FunctionId) -> bool {
        match function {
            // Most runtime functions need a FrameState. A few chosen ones that we know
            // not to call into arbitrary JavaScript, not to throw, and not to lazily
            // deoptimize are allowlisted here and can be called without a FrameState.
            // TODO(conradw): Is it safe?
            FunctionId::Abort
            | FunctionId::AllocateInOldGeneration
            | FunctionId::CreateIterResultObject
            | FunctionId::GrowableSharedArrayBufferByteLength
            | FunctionId::IncBlockCounter
            | FunctionId::NewClosure
            | FunctionId::NewFunctionContext
            | FunctionId::PushBlockContext
            | FunctionId::PushCatchContext
            | FunctionId::StringEqual
            | FunctionId::StringLessThan
            | FunctionId::StringLessThanOrEqual
            | FunctionId::StringGreaterThan
            | FunctionId::StringGreaterThanOrEqual
            | FunctionId::ToFastProperties
            | FunctionId::TraceEnter
            | FunctionId::TraceExit => return false,
            // Some inline intrinsics are also safe to call without a FrameState.
            FunctionId::InlineCreateIterResultObject
            | FunctionId::InlineIncBlockCounter
            | FunctionId::InlineGeneratorClose
            | FunctionId::InlineGeneratorGetResumeMode => return false,
            _ => {}
        }
        // For safety, default to needing a FrameState unless allowlisted.
        true
    }

    pub unsafe fn get_runtime_call_descriptor(
        zone: Ptr<Zone>,
        function_id: FunctionId,
        parameter_count: i32,
        properties: Flags<OperatorProperty, u8>,
        mut flags: Flags<CallDescriptorFlag, u32>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> Ptr<CallDescriptor> {
        let function = Runtime::function_for_id(function_id);
        let return_count = function.result_size as i32;
        let debug_name = function.name;
        if !*lazy_deopt_on_throw.to_ref() && !Self::needs_frame_state_input(function_id) {
            flags = bitand_2(flags, bitnot(CallDescriptorFlag::NeedsFrameState));
        }
        // DCHECK_IMPLIES(lazy_deopt_on_throw, flags & CallDescriptor::NeedsFrameState);
        let descriptor = Self::get_c_entry_stub_call_descriptor_high_to_low(
            zone,
            return_count,
            parameter_count,
            debug_name,
            properties,
            flags,
            C_ENTRY_ENTRYPOINT_TAG,
        );
        descriptor.m().runtime_function_id = optional_2::from_value_2(function_id);
        descriptor
    }

    /// |js_parameter_count| must include BuiltinArguments::NUM_EXTRA_ARGS and
    /// receiver.
    pub unsafe fn get_cpp_builtin_call_descriptor(
        zone: Ptr<Zone>,
        js_parameter_count: i32,
        debug_name: Ptr<i8>,
        properties: Flags<OperatorProperty, u8>,
        flags: Flags<CallDescriptorFlag, u32>,
    ) -> Ptr<CallDescriptor> {
        rt::dcheck!(BuiltinArguments::NUM_EXTRA_ARGS_WITH_RECEIVER <= js_parameter_count);
        Self::get_c_entry_stub_call_descriptor_low_to_high(
            zone,
            1,
            js_parameter_count,
            debug_name,
            properties,
            flags,
            INVALID_ENTRYPOINT_TAG,
        )
    }

    pub unsafe fn get_c_entry_stub_call_descriptor_high_to_low(
        zone: Ptr<Zone>,
        return_count: i32,
        stack_parameter_count: i32,
        debug_name: Ptr<i8>,
        properties: Flags<OperatorProperty, u8>,
        flags: Flags<CallDescriptorFlag, u32>,
        entrypoint_tag: CodeEntrypointTag,
    ) -> Ptr<CallDescriptor> {
        let function_count: usize = 1;
        let num_args_count: usize = 1;
        let context_count: usize = 1;
        let parameter_count = function_count
            .wrapping_add(stack_parameter_count as usize)
            .wrapping_add(num_args_count)
            .wrapping_add(context_count);
        let locations =
            SignatureBuilder::<LocationSignature, LinkageLocation>::new(zone, return_count as usize, parameter_count);
        // Add returns.
        if locations.return_count > 0 {
            locations.add_return_location_signature(regloc(RETURN_REGISTER0, MachineType::AnyTagged()));
        }
        if locations.return_count > 1 {
            locations.add_return_location_signature(regloc(RETURN_REGISTER1, MachineType::AnyTagged()));
        }
        if locations.return_count > 2 {
            locations.add_return_location_signature(regloc(RETURN_REGISTER2, MachineType::AnyTagged()));
        }
        // All parameters for the runtime function go on the stack.
        for i in 0..stack_parameter_count {
            // Convert [0..stack_param_count) to [-stack_param_count, 0) while also
            // reversing the order (argument #0 goes to sp[stack_param_count - 1]).
            let stack_slot = i - stack_parameter_count;
            locations.add_param_location_signature(LinkageLocation::for_caller_frame_slot(
                stack_slot,
                MachineType::AnyTagged(),
            ));
        }
        // Add runtime function itself.
        locations.add_param_location_signature(regloc(RUNTIME_CALL_FUNCTION_REGISTER, MachineType::Pointer()));
        // Add runtime call argument count.
        locations.add_param_location_signature(regloc(RUNTIME_CALL_ARG_COUNT_REGISTER, MachineType::Int32()));
        // Add context.
        locations.add_param_location_signature(regloc(CONTEXT_REGISTER, MachineType::AnyTagged()));
        // The target for runtime calls is a code object.
        let target_type = MachineType::AnyTagged();
        let target_loc = LinkageLocation::for_any_register(MachineType::AnyTagged());
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // properties
        // callee-saved
        // callee-saved fp
        // flags
        // debug name
        zone.make_call_descriptor(
            CallDescriptorKind::CallCodeObject,
            entrypoint_tag,
            target_type,
            target_loc,
            locations.get(),
            stack_parameter_count as usize,
            properties,
            NO_CALLEE_SAVED,
            NO_CALLEE_SAVED_FP,
            flags,
            debug_name,
            RegListBase::new(),
            0,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }

    pub unsafe fn get_c_entry_stub_call_descriptor_low_to_high(
        zone: Ptr<Zone>,
        return_count: i32,
        stack_parameter_count: i32,
        debug_name: Ptr<i8>,
        properties: Flags<OperatorProperty, u8>,
        flags: Flags<CallDescriptorFlag, u32>,
        entrypoint_tag: CodeEntrypointTag,
    ) -> Ptr<CallDescriptor> {
        let function_count: usize = 1;
        let num_args_count: usize = 1;
        let context_count: usize = 1;
        let parameter_count = function_count
            .wrapping_add(stack_parameter_count as usize)
            .wrapping_add(num_args_count)
            .wrapping_add(context_count);
        let locations =
            SignatureBuilder::<LocationSignature, LinkageLocation>::new(zone, return_count as usize, parameter_count);
        // Add returns.
        if locations.return_count > 0 {
            locations.add_return_location_signature(regloc(RETURN_REGISTER0, MachineType::AnyTagged()));
        }
        if locations.return_count > 1 {
            locations.add_return_location_signature(regloc(RETURN_REGISTER1, MachineType::AnyTagged()));
        }
        if locations.return_count > 2 {
            locations.add_return_location_signature(regloc(RETURN_REGISTER2, MachineType::AnyTagged()));
        }
        // All parameters for the runtime function go on the stack.
        for i in 0..stack_parameter_count {
            // Convert [0..stack_param_count) to [-stack_param_count, 0) without
            // reversing the order (element #0 goes to sp[0]).
            let stack_slot = -i - 1;
            locations.add_param_location_signature(LinkageLocation::for_caller_frame_slot(
                stack_slot,
                MachineType::AnyTagged(),
            ));
        }
        // Add runtime function itself.
        locations.add_param_location_signature(regloc(RUNTIME_CALL_FUNCTION_REGISTER, MachineType::Pointer()));
        // Add runtime call argument count.
        locations.add_param_location_signature(regloc(RUNTIME_CALL_ARG_COUNT_REGISTER, MachineType::Int32()));
        // Add context.
        locations.add_param_location_signature(regloc(CONTEXT_REGISTER, MachineType::AnyTagged()));
        // The target for runtime calls is a code object.
        let target_type = MachineType::AnyTagged();
        let target_loc = LinkageLocation::for_any_register(MachineType::AnyTagged());
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // properties
        // callee-saved
        // callee-saved fp
        // flags
        // debug name
        zone.make_call_descriptor(
            CallDescriptorKind::CallCodeObject,
            entrypoint_tag,
            target_type,
            target_loc,
            locations.get(),
            stack_parameter_count as usize,
            properties,
            NO_CALLEE_SAVED,
            NO_CALLEE_SAVED_FP,
            flags,
            debug_name,
            RegListBase::new(),
            0,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }

    /// Calls to JSFunctions should never overwrite the {properties}, but calls to
    /// known builtins might.
    pub unsafe fn get_js_call_descriptor_u16(
        zone: Ptr<Zone>,
        is_osr: bool,
        js_parameter_count: i32,
        expected_parameter_count: u16,
        flags: Flags<CallDescriptorFlag, u32>,
        properties: Flags<OperatorProperty, u8>,
    ) -> Ptr<CallDescriptor> {
        let return_count: usize = 1;
        let context_count: usize = 1;
        let new_target_count: usize = 1;
        let num_args_count: usize = 1;
        let dispatch_handle_count: usize = 1;
        let parameter_count = (js_parameter_count as usize)
            .wrapping_add(new_target_count)
            .wrapping_add(num_args_count)
            .wrapping_add(dispatch_handle_count)
            .wrapping_add(context_count);
        // The JSCallDescriptor must be compatible both with the interface descriptor
        // of JS builtins and with the general JS calling convention (as defined by
        // the JSTrampolineDescriptor). The JS builtin descriptors are already
        // statically asserted to be compatible with the JS calling convention, so
        // here we just ensure compatibility with the JS builtin descriptors.
        // DCHECK_EQ(parameter_count, kJSBuiltinBaseParameterCount + js_parameter_count);
        let locations =
            SignatureBuilder::<LocationSignature, LinkageLocation>::new(zone, return_count, parameter_count);
        // All JS calls have exactly one return value.
        locations.add_return_location_signature(regloc(RETURN_REGISTER0, MachineType::AnyTagged()));
        // All parameters to JS calls go on the stack.
        for i in 0..js_parameter_count {
            let spill_slot_index = -i - 1;
            locations.add_param_location_signature(LinkageLocation::for_caller_frame_slot(
                spill_slot_index,
                MachineType::AnyTagged(),
            ));
        }
        // Add JavaScript call new target value.
        locations.add_param_location_signature(regloc(JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER, MachineType::AnyTagged()));
        // Add JavaScript call argument count.
        locations.add_param_location_signature(regloc(JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER, MachineType::Int32()));
        // Add dispatch handle.
        locations.add_param_location_signature(regloc(JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, MachineType::Int32()));
        // Add context.
        locations.add_param_location_signature(regloc(CONTEXT_REGISTER, MachineType::AnyTagged()));
        // The target for JS function calls is the JSFunction object.
        let target_type = MachineType::AnyTagged();
        // When entering into an OSR function from unoptimized code the JSFunction
        // is not in a register, but it is on the stack in the marker spill slot.
        // For kind == JSDescKind::Builtin, we should still use the regular
        // JS_FUNCTION_REGISTER, so that frame attribution for stack traces works.
        let target_loc: LinkageLocation = if is_osr {
            LinkageLocation::for_saved_caller_function()
        } else {
            regloc(JS_FUNCTION_REGISTER, target_type)
        };
        let descriptor_kind = CallDescriptorKind::CallJSFunction;
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // properties
        // callee-saved
        // callee-saved fp
        // flags
        // debug name
        // allocatable_registers
        // return_slot_count
        // signature_hash
        // expected_parameter_count
        zone.make_call_descriptor(
            descriptor_kind,
            JS_ENTRYPOINT_TAG,
            target_type,
            target_loc,
            locations.get(),
            js_parameter_count as usize,
            properties,
            NO_CALLEE_SAVED,
            NO_CALLEE_SAVED_FP,
            flags,
            c"js-call".p(),
            RegListBase::new(),
            0,
            INVALID_WASM_SIGNATURE_HASH,
            expected_parameter_count,
        )
    }

    /// TODO(turbofan): cache call descriptors for code stub calls.
    /// TODO(jgruber): Clean up stack parameter count handling. The descriptor
    /// already knows the formal stack parameter count and ideally only additional
    /// stack parameters should be passed into this method. All call-sites should
    /// be audited for correctness (e.g. many used to assume a stack parameter count
    /// of 0).
    pub unsafe fn get_stub_call_descriptor(
        zone: Ptr<Zone>,
        descriptor: Ptr<CallInterfaceDescriptor>,
        stack_parameter_count: i32,
        flags: Flags<CallDescriptorFlag, u32>,
        properties: Flags<OperatorProperty, u8>,
        stub_mode: StubCallMode,
    ) -> Ptr<CallDescriptor> {
        let register_parameter_count = descriptor.get_register_parameter_count();
        let js_parameter_count = register_parameter_count.wrapping_add(stack_parameter_count);
        let context_count: i32 = if descriptor.has_context_parameter() { 1 } else { 0 };
        let parameter_count = js_parameter_count.wrapping_add(context_count) as usize;
        rt::dcheck!(stack_parameter_count >= descriptor.get_stack_parameter_count());
        let return_count = descriptor.get_return_count();
        let locations =
            SignatureBuilder::<LocationSignature, LinkageLocation>::new(zone, return_count as usize, parameter_count);
        // Add returns.
        for i in 0..return_count {
            let type_ = descriptor.get_return_type(i);
            if is_floating_point(type_.representation()) {
                let reg = descriptor.get_double_register_return(i);
                locations.add_return_location_signature(regloc_xmm_register(reg, type_));
            } else {
                let reg = descriptor.get_register_return(i);
                locations.add_return_location_signature(regloc(reg, type_));
            }
        }
        // Add parameters in registers and on the stack.
        // The first |register_parameter_count| parameters go in registers.
        for i in 0..register_parameter_count {
            let type_ = descriptor.get_parameter_type(i);
            if is_floating_point(type_.representation()) {
                let reg = descriptor.get_double_register_parameter(i);
                locations.add_param_location_signature(regloc_xmm_register(reg, type_));
            } else {
                let reg = descriptor.get_register_parameter(i);
                locations.add_param_location_signature(regloc(reg, type_));
            }
        }
        // The rest of the parameters go on the stack.
        let descriptor_parameter_count = descriptor.get_parameter_count();
        if matches!(descriptor.get_stack_argument_order(), StackArgumentOrder::HighToLow) {
            for i in register_parameter_count..js_parameter_count {
                // Convert [0..stack_param_count) to [-stack_param_count, 0) while also
                // reversing the order (argument #0 goes to sp[stack_param_count - 1]).
                let stack_slot = i.wrapping_sub(register_parameter_count).wrapping_sub(stack_parameter_count);
                locations.add_param_location_signature(LinkageLocation::for_caller_frame_slot(
                    stack_slot,
                    if i < descriptor_parameter_count {
                        descriptor.get_parameter_type(i)
                    } else {
                        MachineType::AnyTagged()
                    },
                ));
            }
        } else {
            rt::dcheck!(matches!(descriptor.get_stack_argument_order(), StackArgumentOrder::LowToHigh));
            for i in register_parameter_count..js_parameter_count {
                // Convert [0..stack_param_count) to [-stack_param_count, 0) without
                // reversing the order (element #0 goes to sp[0]).
                let stack_slot = i.wrapping_sub(register_parameter_count).wrapping_neg().wrapping_sub(1);
                locations.add_param_location_signature(LinkageLocation::for_caller_frame_slot(
                    stack_slot,
                    if i < descriptor_parameter_count {
                        descriptor.get_parameter_type(i)
                    } else {
                        MachineType::AnyTagged()
                    },
                ));
            }
        }
        // Add context.
        if context_count != 0 {
            locations.add_param_location_signature(regloc(CONTEXT_REGISTER, MachineType::AnyTagged()));
        }
        // The target for stub calls depends on the requested mode.
        let mut kind = CallDescriptorKind::CallCodeObject;
        let target_type: MachineType = match stub_mode {
            StubCallMode::CallCodeObject => {
                kind = CallDescriptorKind::CallCodeObject;
                MachineType::AnyTagged()
            }
            StubCallMode::CallWasmRuntimeStub => {
                kind = CallDescriptorKind::CallWasmFunction;
                MachineType::Pointer()
            }
            StubCallMode::CallBuiltinPointer => {
                kind = CallDescriptorKind::CallBuiltinPointer;
                MachineType::AnyTagged()
            }
        };
        let allocatable_registers = descriptor.allocatable_registers();
        let mut callee_saved_registers = NO_CALLEE_SAVED;
        if descriptor.callee_save_registers() {
            callee_saved_registers = allocatable_registers;
            // DCHECK(!callee_saved_registers.is_empty());
        }
        let target_loc = LinkageLocation::for_any_register(target_type);
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // properties
        // callee-saved registers
        // callee-saved fp
        // flags
        // debug name
        zone.make_call_descriptor(
            kind,
            descriptor.tag(),
            target_type,
            target_loc,
            locations.get(),
            stack_parameter_count as usize,
            properties,
            callee_saved_registers,
            NO_CALLEE_SAVED_FP,
            flags,
            descriptor.debug_name(),
            allocatable_registers,
            0,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }

    pub unsafe fn get_bytecode_dispatch_call_descriptor(
        zone: Ptr<Zone>,
        descriptor: Ptr<CallInterfaceDescriptor>,
        stack_parameter_count: i32,
    ) -> Ptr<CallDescriptor> {
        let register_parameter_count = descriptor.get_register_parameter_count();
        let parameter_count = register_parameter_count.wrapping_add(stack_parameter_count);
        rt::dcheck!(descriptor.get_return_count() == 1);
        let locations = SignatureBuilder::<LocationSignature, LinkageLocation>::new(zone, 1, parameter_count as usize);
        locations.add_return_location_signature(regloc(RETURN_REGISTER0, descriptor.get_return_type(0)));
        // Add parameters in registers and on the stack.
        for i in 0..parameter_count {
            if i < register_parameter_count {
                // The first parameters go in registers.
                let reg = descriptor.get_register_parameter(i);
                let type_ = descriptor.get_parameter_type(i);
                locations.add_param_location_signature(regloc(reg, type_));
            } else {
                // The rest of the parameters go on the stack.
                let stack_slot = i.wrapping_sub(register_parameter_count).wrapping_sub(stack_parameter_count);
                locations.add_param_location_signature(LinkageLocation::for_caller_frame_slot(
                    stack_slot,
                    MachineType::AnyTagged(),
                ));
            }
        }
        // The target for interpreter dispatches is a code entry address.
        let target_type = MachineType::Pointer();
        let target_loc = LinkageLocation::for_any_register(target_type);
        let flags =
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::FixedTargetRegister);
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // callee-saved registers
        // callee-saved fp
        // flags
        let a = locations.get();
        let a_2 = descriptor.debug_name();
        zone.make_call_descriptor(
            CallDescriptorKind::CallAddress,
            BYTECODE_HANDLER_ENTRYPOINT_TAG,
            target_type,
            target_loc,
            a,
            stack_parameter_count as usize,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            NO_CALLEE_SAVED,
            NO_CALLEE_SAVED_FP,
            flags,
            a_2,
            RegListBase::new(),
            0,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }

    /// Get the location where an incoming OSR value is stored.
    pub unsafe fn get_osr_value_location(&self, index: i32) -> LinkageLocation {
        check!(self.incoming.is_js_function_call(), c"incoming_->IsJSFunctionCall()");
        let parameter_count_with_receiver = self.incoming.js_parameter_count() as i32;
        let first_stack_slot = OsrHelper::first_stack_slot_index(parameter_count_with_receiver.wrapping_sub(1));
        if index == Self::OSR_CONTEXT_SPILL_SLOT_INDEX {
            let context_index = Self::get_js_call_context_param_index(parameter_count_with_receiver);
            self.get_parameter_location(context_index)
        } else if index >= first_stack_slot {
            // Local variable stored in this (callee) stack.
            let spill_index =
                index.wrapping_sub(first_stack_slot).wrapping_add(StandardFrameConstants::FIXED_SLOT_COUNT);
            LinkageLocation::for_callee_frame_slot(spill_index, MachineType::AnyTagged())
        } else {
            // Parameter. Use the assigned location from the incoming call descriptor.
            self.get_parameter_location(index)
        }
    }
}

#[inline]
pub unsafe fn is_tagged_reg(loc: LinkageLocation, reg: Register) -> bool {
    loc.is_register()
        && loc.as_register() == reg.code() as i32
        && can_be_tagged_pointer(loc.get_type().representation())
}

impl Linkage {
    pub unsafe fn parameter_has_secondary_location(&self, index: i32) -> bool {
        // TODO(titzer): this should be configurable, not call-type specific.
        if self.incoming.is_js_function_call() {
            let loc = self.get_parameter_location(index);
            return is_tagged_reg(loc, JS_FUNCTION_REGISTER) || is_tagged_reg(loc, CONTEXT_REGISTER);
        }
        if self.incoming.is_any_wasm_function_call()
            || self.incoming.is_wasm_import_wrapper()
            || self.incoming.is_wasm_capi_function()
        {
            let loc = self.get_parameter_location(index);
            return is_tagged_reg(loc, WASM_IMPLICIT_ARG_REGISTER);
        }
        false
    }

    pub unsafe fn get_parameter_secondary_location(&self, index: i32) -> LinkageLocation {
        // TODO(titzer): these constants are necessary due to offset/slot# mismatch
        rt::dcheck!(self.parameter_has_secondary_location(index));
        let loc = self.get_parameter_location(index);
        // TODO(titzer): this should be configurable, not call-type specific.
        if self.incoming.is_js_function_call() {
            if is_tagged_reg(loc, JS_FUNCTION_REGISTER) {
                return LinkageLocation::for_callee_frame_slot(JS_FUNCTION_SLOT, MachineType::AnyTagged());
            } else {
                rt::dcheck!(is_tagged_reg(loc, CONTEXT_REGISTER));
                return LinkageLocation::for_callee_frame_slot(JS_CONTEXT_SLOT, MachineType::AnyTagged());
            }
        }
        if self.incoming.is_any_wasm_function_call()
            || self.incoming.is_wasm_import_wrapper()
            || self.incoming.is_wasm_capi_function()
        {
            rt::dcheck!(is_tagged_reg(loc, WASM_IMPLICIT_ARG_REGISTER));
            return LinkageLocation::for_callee_frame_slot(WASM_INSTANCE_DATA_SLOT, MachineType::AnyTagged());
        }
        unreachable!()
    }
}

/// TODO(titzer): these constants are necessary due to offset/slot# mismatch
pub const JS_CONTEXT_SLOT: i32 = 2 + CommonFrameConstants::CP_SLOT_COUNT;

pub const JS_FUNCTION_SLOT: i32 = 3 + CommonFrameConstants::CP_SLOT_COUNT;

pub const WASM_INSTANCE_DATA_SLOT: i32 = 3 + CommonFrameConstants::CP_SLOT_COUNT;
