// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/linkage.cc, src/compiler/linkage.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::vector::vector;
use crate::src::base::flags::{Flags, bitand_2, bitand_4};
use crate::src::base::logging::{check, cmp_lt_impl, cmp_ne_impl_usize, unreachable, v8_fatal};
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::codegen::interface_descriptors::{CallInterfaceDescriptor, StackArgumentOrder};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, is_floating_point};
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
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code_kind::CodeKind;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::sandbox::code_entrypoint_tag::{
    BYTECODE_HANDLER_ENTRYPOINT_TAG, CODE_ENTRYPOINT_TAG_SHIFT, C_ENTRY_ENTRYPOINT_TAG, CodeEntrypointTag,
    INVALID_ENTRYPOINT_TAG, JS_ENTRYPOINT_TAG,
};
use crate::src::zone::zone::Zone;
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
    pub location_sig: *const LocationSignature,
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
    pub debug_name: *const i8,
    pub signature_hash: usize,
    /// If this is a descriptor for a call to a runtime function,
    /// {runtime_function_id} will contain the corresponding ID.
    pub runtime_function_id: optional<FunctionId>,
    pub gp_param_count: optional<usize>,
    pub fp_param_count: optional<usize>,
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
        this: *mut Self,
        kind: CallDescriptorKind,
        tag: CodeEntrypointTag,
        target_type: MachineType,
        target_loc: LinkageLocation,
        location_sig: *mut LocationSignature,
        param_slot_count: usize,
        properties: Flags<OperatorProperty, u8>,
        callee_saved_registers: RegListBase<Register>,
        callee_saved_fp_registers: RegListBase<XMMRegister>,
        flags: Flags<CallDescriptorFlag, u32>,
        debug_name: *const i8,
        allocatable_registers: RegListBase<Register>,
        return_slot_count: usize,
        signature_hash: usize,
        expected_parameter_count: u16,
    ) {
        (*this).kind = kind;
        (*this).tag = tag;
        (*this).target_type = target_type;
        (*this).target_loc = target_loc;
        (*this).location_sig = location_sig;
        (*this).param_slot_count = param_slot_count;
        (*this).return_slot_count = return_slot_count;
        (*this).expected_parameter_count = expected_parameter_count;
        (*this).properties = properties;
        (*this).callee_saved_registers = callee_saved_registers;
        (*this).callee_saved_fp_registers = callee_saved_fp_registers;
        (*this).allocatable_registers = allocatable_registers;
        (*this).flags = flags;
        (*this).debug_name = debug_name;
        (*this).signature_hash = signature_hash;
        (*this).runtime_function_id = optional::<FunctionId>::new_function_id();
        (*this).gp_param_count = optional::<usize>::new_2();
        (*this).fp_param_count = optional::<usize>::new_2();
        if matches!(kind, CallDescriptorKind::CallWasmFunctionIndirect) {
            let _cmp = cmp_ne_impl_usize(signature_hash, INVALID_WASM_SIGNATURE_HASH);
            rt::check!(_cmp, v8_fatal, c"signature_hash != kInvalidWasmSignatureHash");
        }
    }

    /// Returns the kind of this call.
    #[inline]
    pub unsafe fn kind(this: *const Self) -> CallDescriptorKind { (*this).kind }

    /// Returns the entrypoint tag for this call.
    #[inline]
    pub unsafe fn tag(this: *const Self) -> CodeEntrypointTag { (*this).tag }

    /// Returns the entrypoint tag for this call, shifted to the right by
    /// CODE_ENTRYPOINT_TAG_SHIFT so that it fits into a 32-bit immediate.
    #[inline]
    pub unsafe fn shifted_tag(this: *const Self) -> u32 {
        const { assert!(CODE_ENTRYPOINT_TAG_SHIFT >= 32) };
        ((*this).tag >> CODE_ENTRYPOINT_TAG_SHIFT) as u32
    }

    /// Returns {true} if this descriptor is a call to a Code object.
    #[inline]
    pub unsafe fn is_code_object_call(this: *const Self) -> bool {
        matches!((*this).kind, CallDescriptorKind::CallCodeObject)
    }

    /// Returns {true} if this descriptor is a call to a C function.
    #[inline]
    pub unsafe fn is_c_function_call(this: *const Self) -> bool {
        matches!((*this).kind, CallDescriptorKind::CallAddress)
    }

    /// Returns {true} if this descriptor is a call to a JSFunction.
    #[inline]
    pub unsafe fn is_js_function_call(this: *const Self) -> bool {
        matches!((*this).kind, CallDescriptorKind::CallJSFunction)
    }

    /// Returns {true} if this descriptor is a direct call to a WebAssembly
    /// function.
    #[inline]
    pub unsafe fn is_direct_wasm_function_call(this: *const Self) -> bool {
        matches!((*this).kind, CallDescriptorKind::CallWasmFunction)
    }

    /// Returns {true} if this descriptor is a indirect call to a WebAssembly
    /// function.
    #[inline]
    pub unsafe fn is_indirect_wasm_function_call(this: *const Self) -> bool {
        matches!((*this).kind, CallDescriptorKind::CallWasmFunctionIndirect)
    }

    /// Returns {true} if this descriptor is either a direct or an indirect call to
    /// a WebAssembly function.
    #[inline]
    pub unsafe fn is_any_wasm_function_call(this: *const Self) -> bool {
        Self::is_direct_wasm_function_call(this) || Self::is_indirect_wasm_function_call(this)
    }

    /// Returns {true} if this descriptor is a call to a WebAssembly function.
    #[inline]
    pub unsafe fn is_wasm_import_wrapper(this: *const Self) -> bool {
        matches!((*this).kind, CallDescriptorKind::CallWasmImportWrapper)
    }

    /// Returns {true} if this descriptor is a call to a Wasm C API function.
    #[inline]
    pub unsafe fn is_wasm_capi_function(this: *const Self) -> bool {
        matches!((*this).kind, CallDescriptorKind::CallWasmCapiFunction)
    }

    #[inline]
    pub unsafe fn is_builtin_pointer_call(this: *const Self) -> bool {
        matches!((*this).kind, CallDescriptorKind::CallBuiltinPointer)
    }

    #[inline]
    pub unsafe fn requires_frame_as_incoming(this: *const Self) -> bool {
        if Self::is_c_function_call(this) || Self::is_js_function_call(this) {
            return true;
        }
        if Self::is_any_wasm_function_call(this) {
            return true;
        }
        if Self::callee_saved_registers(this).ne(NO_CALLEE_SAVED) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn requires_entrypoint_tag_for_call(this: *const Self) -> bool { Self::is_code_object_call(this) }

    /// The number of return values from this call.
    #[inline]
    pub unsafe fn return_count(this: *const Self) -> usize { LocationSignature::return_count((*this).location_sig) }

    /// The number of C parameters to this call. The following invariant
    /// should hold true:
    /// parameter_count() == gp_parameter_count() + fp_parameter_count()
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> usize {
        LocationSignature::parameter_count((*this).location_sig)
    }

    /// The number of general purpose C parameters to this call.
    #[inline]
    pub unsafe fn gp_parameter_count(this: *const Self) -> usize {
        if !(*(this as *mut Self)).gp_param_count.to_bool() {
            Self::compute_param_counts(this);
        }
        *optional::value_mut(&raw mut (*(this as *mut Self)).gp_param_count)
    }

    /// The number of floating point C parameters to this call.
    #[inline]
    pub unsafe fn fp_parameter_count(this: *const Self) -> usize {
        if !(*(this as *mut Self)).fp_param_count.to_bool() {
            Self::compute_param_counts(this);
        }
        *optional::value_mut(&raw mut (*(this as *mut Self)).fp_param_count)
    }

    /// The number of stack parameter slots to the call.
    #[inline]
    pub unsafe fn parameter_slot_count(this: *const Self) -> usize { (*this).param_slot_count }

    /// The number of stack return value slots from the call.
    #[inline]
    pub unsafe fn return_slot_count(this: *const Self) -> usize { (*this).return_slot_count }

    /// The expected formal parameter count of the target JSFunction. It's used
    /// for ensuring that potentially adapted number of arguments pushed on the
    /// stack matches the target function's parameter count read from the dispatch
    /// table entry (V8 sandbox only).
    #[inline]
    // DCHECK(is_js_function_call());
    pub unsafe fn expected_parameter_count(this: *const Self) -> u16 { (*this).expected_parameter_count }

    /// The number of parameters to the JS function call.
    #[inline]
    // DCHECK(is_js_function_call());
    pub unsafe fn js_parameter_count(this: *const Self) -> usize { (*this).param_slot_count }

    /// The total number of inputs to this call, which includes the target,
    /// receiver, context, etc.
    /// TODO(titzer): this should input the framestate input too.
    #[inline]
    pub unsafe fn input_count(this: *const Self) -> usize {
        1usize.wrapping_add(LocationSignature::parameter_count((*this).location_sig))
    }

    #[inline]
    pub unsafe fn frame_state_count(this: *const Self) -> usize {
        (if Self::needs_frame_state(this) { 1i32 } else { 0i32 }) as usize
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<CallDescriptorFlag, u32> { (*this).flags }

    #[inline]
    pub unsafe fn needs_frame_state(this: *const Self) -> bool {
        bitand_4(Self::flags(this), CallDescriptorFlag::NeedsFrameState).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn initialize_root_register(this: *const Self) -> bool {
        bitand_4(Self::flags(this), CallDescriptorFlag::InitializeRootRegister).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn needs_caller_saved_registers(this: *const Self) -> bool {
        bitand_4(Self::flags(this), CallDescriptorFlag::CallerSavedRegisters).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn needs_caller_saved_fp_registers(this: *const Self) -> bool {
        bitand_4(Self::flags(this), CallDescriptorFlag::CallerSavedFPRegisters).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn is_tail_call_for_tier_up(this: *const Self) -> bool {
        bitand_4(Self::flags(this), CallDescriptorFlag::IsTailCallForTierUp).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn get_return_location(this: *const Self, index: usize) -> LinkageLocation {
        LocationSignature::get_return((*this).location_sig, index)
    }

    #[inline]
    pub unsafe fn get_input_location(this: *const Self, index: usize) -> LinkageLocation {
        if index == 0 {
            return (*this).target_loc;
        }
        LocationSignature::get_param((*this).location_sig, index - 1)
    }

    #[inline]
    pub unsafe fn get_return_type(this: *const Self, index: usize) -> MachineType {
        LocationSignature::get_return((*this).location_sig, index).get_type()
    }

    #[inline]
    pub unsafe fn get_input_type(this: *const Self, index: usize) -> MachineType {
        if index == 0 {
            return (*this).target_type;
        }
        LocationSignature::get_param((*this).location_sig, index - 1).get_type()
    }

    #[inline]
    pub unsafe fn get_parameter_type(this: *const Self, index: usize) -> MachineType {
        LocationSignature::get_param((*this).location_sig, index).get_type()
    }

    /// Operator properties describe how this call can be optimized, if at all.
    #[inline]
    pub unsafe fn properties(this: *const Self) -> Flags<OperatorProperty, u8> { (*this).properties }

    /// Get the callee-saved registers, if any, across this call.
    #[inline]
    pub unsafe fn callee_saved_registers(this: *const Self) -> RegListBase<Register> { (*this).callee_saved_registers }

    /// Get the callee-saved FP registers, if any, across this call.
    #[inline]
    pub unsafe fn callee_saved_fp_registers(this: *const Self) -> RegListBase<XMMRegister> {
        (*this).callee_saved_fp_registers
    }

    #[inline]
    pub unsafe fn debug_name(this: *const Self) -> *const i8 { (*this).debug_name }

    #[inline]
    pub unsafe fn allocatable_registers(this: *const Self) -> RegListBase<Register> { (*this).allocatable_registers }

    #[inline]
    pub unsafe fn has_restricted_allocatable_registers(this: *const Self) -> bool {
        !(*this).allocatable_registers.is_empty()
    }

    #[inline]
    pub unsafe fn runtime_function_id(this: *const Self) -> optional<FunctionId> { (*this).runtime_function_id }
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
    pub incoming: *mut CallDescriptor,
}
const _: () = assert!(Linkage::JS_CALL_CLOSURE_PARAM_INDEX == -1);

impl Linkage {
    #[inline]
    pub unsafe fn new(incoming: *mut CallDescriptor) -> Self { Self { incoming } }

    /// The call descriptor for this compilation unit describes the locations
    /// of incoming parameters and the outgoing return value(s).
    #[inline]
    pub unsafe fn get_incoming_descriptor(this: *const Self) -> *mut CallDescriptor { (*this).incoming }

    #[inline]
    pub unsafe fn get_js_call_descriptor(
        zone: *mut Zone,
        is_osr: bool,
        js_parameter_count: i32,
        flags: Flags<CallDescriptorFlag, u32>,
        properties: Flags<OperatorProperty, u8>,
    ) -> *mut CallDescriptor {
        Self::get_js_call_descriptor_u16(zone, is_osr, js_parameter_count, js_parameter_count as u16, flags, properties)
    }

    /// Get the location of an (incoming) parameter to this function.
    #[inline]
    pub unsafe fn get_parameter_location(this: *const Self, index: i32) -> LinkageLocation {
        // + 1 to skip target.
        CallDescriptor::get_input_location((*this).incoming, index.wrapping_add(1) as usize)
    }

    /// Get the machine type of an (incoming) parameter to this function.
    #[inline]
    pub unsafe fn get_parameter_type(this: *const Self, index: i32) -> MachineType {
        // + 1 to skip target.
        CallDescriptor::get_input_type((*this).incoming, index.wrapping_add(1) as usize)
    }

    /// Get the location where this function should place its return value.
    #[inline]
    pub unsafe fn get_return_location(this: *const Self, index: usize) -> LinkageLocation {
        CallDescriptor::get_return_location((*this).incoming, index)
    }

    /// Get the machine type of this function's return value.
    #[inline]
    pub unsafe fn get_return_type(this: *const Self, index: usize) -> MachineType {
        CallDescriptor::get_return_type((*this).incoming, index)
    }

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
    LinkageLocation::for_register(reg.base.code() as i32, type_)
}

#[inline]
pub unsafe fn regloc_xmm_register(reg: XMMRegister, type_: MachineType) -> LinkageLocation {
    LinkageLocation::for_register(reg.base.code() as i32, type_)
}

pub unsafe fn print_call_descriptor_kind(os: *mut ostream, k: *const CallDescriptorKind) -> *mut ostream {
    match *k {
        CallDescriptorKind::CallCodeObject => {
            print_str(os, c"Code".as_ptr());
        }
        CallDescriptorKind::CallJSFunction => {
            print_str(os, c"JS".as_ptr());
        }
        CallDescriptorKind::CallAddress => {
            print_str(os, c"Addr".as_ptr());
        }
        CallDescriptorKind::CallWasmCapiFunction => {
            print_str(os, c"WasmExit".as_ptr());
        }
        CallDescriptorKind::CallWasmFunction => {
            print_str(os, c"WasmFunction".as_ptr());
        }
        CallDescriptorKind::CallWasmFunctionIndirect => {
            print_str(os, c"WasmFunctionIndirect".as_ptr());
        }
        CallDescriptorKind::CallWasmImportWrapper => {
            print_str(os, c"WasmImportWrapper".as_ptr());
        }
        CallDescriptorKind::ResumeWasmContinuation => {
            print_str(os, c"WasmResumeContinuation".as_ptr());
        }
        CallDescriptorKind::CallBuiltinPointer => {
            print_str(os, c"BuiltinPointer".as_ptr());
        }
    }
    os
}

pub unsafe fn print_call_descriptor(os: *mut ostream, d: *const CallDescriptor) -> *mut ostream {
    // TODO(svenpanne) Output properties etc. and be less cryptic.
    ostream::shl_usize(
        print_str(
            ostream::shl_usize(
                print_str(
                    ostream::shl_usize(
                        print_str(
                            ostream::shl_usize(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_call_descriptor_kind(os, &CallDescriptor::kind(d)),
                                            c":".as_ptr(),
                                        ),
                                        CallDescriptor::debug_name(d),
                                    ),
                                    c":r".as_ptr(),
                                ),
                                CallDescriptor::return_count(d),
                            ),
                            c"s".as_ptr(),
                        ),
                        CallDescriptor::parameter_slot_count(d),
                    ),
                    c"i".as_ptr(),
                ),
                CallDescriptor::input_count(d),
            ),
            c"f".as_ptr(),
        ),
        CallDescriptor::frame_state_count(d),
    )
}

impl CallDescriptor {
    pub unsafe fn get_machine_signature(this: *const Self, zone: *mut Zone) -> *mut MachineSignature {
        let param_count = Self::parameter_count(this);
        let return_count = Self::return_count(this);
        let types = Zone::allocate_array::<MachineType>(zone, param_count.wrapping_add(return_count));
        let mut current: i32 = 0;
        for i in 0..return_count {
            *types.offset(current as isize) = Self::get_return_type(this, i);
            current = current.wrapping_add(1);
        }
        for i in 0..param_count {
            *types.offset(current as isize) = Self::get_parameter_type(this, i);
            current = current.wrapping_add(1);
        }
        Zone::make(zone, MachineSignature::new(return_count, param_count, types))
    }

    /// Difference between the number of parameter slots of *this* and
    /// *tail_caller* (callee minus caller).
    pub unsafe fn get_stack_parameter_delta(this: *const Self, tail_caller: *const Self) -> i32 {
        // In the is_tail_call_for_tier_up case, the callee has
        // identical linkage and runtime arguments to the caller, thus the stack
        // parameter delta is 0. We don't explicitly pass the runtime arguments as
        // inputs to the tail_call node, since they already exist on the stack.
        if Self::is_tail_call_for_tier_up(this) {
            return 0;
        }
        // Add padding if necessary before computing the stack parameter delta.
        let callee_slots_above_sp = add_argument_padding_slots(Self::get_offset_to_returns(this));
        let tail_caller_slots_above_sp = add_argument_padding_slots(Self::get_offset_to_returns(tail_caller));
        let stack_param_delta = callee_slots_above_sp.wrapping_sub(tail_caller_slots_above_sp);
        rt::dcheck!(!should_pad_arguments(stack_param_delta));
        stack_param_delta
    }

    /// Returns the offset to the area below the parameter slots on the stack,
    /// relative to callee slot 0, the return address. If there are no parameter
    /// slots, returns +1.
    pub unsafe fn get_offset_to_first_unused_stack_slot(this: *const Self) -> i32 {
        let mut offset = FIRST_CALLER_SLOT_OFFSET;
        let mut i: usize = 0;
        while i < Self::input_count(this) {
            let operand = Self::get_input_location(this, i);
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
    pub unsafe fn get_offset_to_returns(this: *const Self) -> i32 {
        // Find the return slot with the least offset relative to the callee.
        let mut offset = NO_CALLER_SLOT_OFFSET;
        let mut i: usize = 0;
        while i < Self::return_count(this) {
            let operand = Self::get_return_location(this, i);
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
        let last_argument_slot = Self::get_offset_to_first_unused_stack_slot(this).wrapping_sub(1);
        offset = add_argument_padding_slots(last_argument_slot);
        rt::dcheck!(!(offset == 0) || Self::parameter_slot_count(this) == 0);
        offset
    }

    /// Returns two 16-bit numbers packed together: (first slot << 16) | num_slots.
    pub unsafe fn get_tagged_parameter_slots(this: *const Self) -> u32 {
        let mut count: u32 = 0;
        let mut untagged_count: u32 = 0;
        let mut first_offset = MAX_INT as u32;
        let mut i: usize = 0;
        while i < Self::input_count(this) {
            let operand = Self::get_input_location(this, i);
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

    pub unsafe fn can_tail_call(this: *const Self, callee: *const Self) -> bool {
        if Self::return_count(this) != Self::return_count(callee) {
            return false;
        }
        let stack_returns_delta = Self::get_offset_to_returns(this).wrapping_sub(Self::get_offset_to_returns(callee));
        let mut i: usize = 0;
        while i < Self::return_count(this) {
            if Self::get_return_location(this, i).is_caller_frame_slot()
                && Self::get_return_location(callee, i).is_caller_frame_slot()
            {
                if Self::get_return_location(this, i).as_caller_frame_slot().wrapping_add(stack_returns_delta)
                    != Self::get_return_location(callee, i).as_caller_frame_slot()
                {
                    return false;
                }
            } else if !LinkageLocation::is_same_location(
                &Self::get_return_location(this, i),
                &Self::get_return_location(callee, i),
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
    pub unsafe fn calculate_fixed_frame_size(this: *const Self, code_kind: CodeKind) -> i32 {
        match (*this).kind {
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
    pub unsafe fn signature_hash(this: *const Self) -> usize { (*this).signature_hash }

    pub unsafe fn to_encoded_c_signature(this: *const Self) -> EncodedCSignature {
        let parameter_count = Self::parameter_count(this) as i32;
        let mut sig = EncodedCSignature::new(parameter_count);
        let _cmp = cmp_lt_impl(parameter_count, EncodedCSignature::INVALID_PARAM_COUNT);
        rt::check!(_cmp, v8_fatal, c"parameter_count < EncodedCSignature::kInvalidParamCount");
        for i in 0..parameter_count {
            if is_floating_point(Self::get_parameter_type(this, i as usize).representation()) {
                EncodedCSignature::set_float(&raw mut sig, i);
            }
        }
        if Self::return_count(this) > 0 {
            rt::dcheck!(1 == Self::return_count(this));
            if is_floating_point(Self::get_return_type(this, 0).representation()) {
                if matches!(Self::get_return_type(this, 0).representation(), MachineRepresentation::Float64) {
                    EncodedCSignature::set_return_float64(&raw mut sig);
                } else {
                    EncodedCSignature::set_return_float32(&raw mut sig);
                }
            }
        }
        sig
    }

    pub unsafe fn compute_param_counts(this: *const Self) {
        optional::<usize>::assign_value_usize(&raw mut (*(this as *mut Self)).gp_param_count, 0);
        optional::<usize>::assign_value_usize(&raw mut (*(this as *mut Self)).fp_param_count, 0);
        let mut i: usize = 0;
        while i < Self::parameter_count(this) {
            if is_floating_point(Self::get_parameter_type(this, i).representation()) {
                let p = optional::value_mut(&raw mut (*(this as *mut Self)).fp_param_count);
                *p = (*p).wrapping_add(1);
            } else {
                let p = optional::value_mut(&raw mut (*(this as *mut Self)).gp_param_count);
                *p = (*p).wrapping_add(1);
            }
            i += 1;
        }
    }
}

pub unsafe fn replace_type_in_call_descriptor_with(
    zone: *mut Zone,
    call_descriptor: *const CallDescriptor,
    num_replacements: usize,
    from: MachineType,
    to: MachineType,
) -> *mut CallDescriptor {
    // The last parameter may be the special callable parameter. In that case we
    // have to preserve it as the last parameter, i.e. we allocate it in the new
    // location signature again in the same register.
    let extra_callable_param = CallDescriptor::get_input_location(
        call_descriptor,
        CallDescriptor::input_count(call_descriptor).wrapping_sub(1),
    )
    .eq(LinkageLocation::for_register(JS_FUNCTION_REGISTER.base.code() as i32, MachineType::TaggedPointer()));
    let mut return_count = CallDescriptor::return_count(call_descriptor);
    // To recover the function parameter count, disregard the instance parameter,
    // and the extra callable parameter if present.
    let mut parameter_count =
        CallDescriptor::parameter_count(call_descriptor)
            .wrapping_sub(if extra_callable_param { 2i32 } else { 1i32 } as usize);
    // Precompute if the descriptor contains {from}.
    let mut needs_change = false;
    let mut i: usize = 0;
    while !needs_change && i < return_count {
        needs_change = CallDescriptor::get_return_type(call_descriptor, i).eq(from);
        i += 1;
    }
    let mut i: usize = 1;
    while !needs_change && i < parameter_count.wrapping_add(1) {
        needs_change = CallDescriptor::get_parameter_type(call_descriptor, i).eq(from);
        i += 1;
    }
    if !needs_change {
        return call_descriptor as *mut CallDescriptor;
    }
    rt::scoped!(vector<MachineType, allocator<MachineType>>, reps = vector::<MachineType, allocator<MachineType>>::new());
    let mut i: usize = 0;
    let limit = return_count;
    while i < limit {
        let initial_type = CallDescriptor::get_return_type(call_descriptor, i);
        if initial_type.eq(from) {
            for _ in 0..num_replacements {
                vector::push_back_copy(&raw mut reps, to);
            }
            return_count = return_count.wrapping_add(num_replacements.wrapping_sub(1));
        } else {
            vector::push_back_copy(&raw mut reps, initial_type);
        }
        i += 1;
    }
    // Disregard the instance (first) parameter.
    let mut i: usize = 1;
    let limit = parameter_count.wrapping_add(1);
    while i < limit {
        let initial_type = CallDescriptor::get_parameter_type(call_descriptor, i);
        if initial_type.eq(from) {
            for _ in 0..num_replacements {
                vector::push_back_copy(&raw mut reps, to);
            }
            parameter_count = parameter_count.wrapping_add(num_replacements.wrapping_sub(1));
        } else {
            vector::push_back_copy(&raw mut reps, initial_type);
        }
        i += 1;
    }
    let sig = MachineSignature::new(return_count, parameter_count, vector::data_mut(&raw mut reps));
    let mut parameter_slots: i32 = 0;
    let mut return_slots: i32 = 0;
    let location_sig =
        build_locations(zone, &raw const sig, extra_callable_param, &raw mut parameter_slots, &raw mut return_slots);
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
    let a = CallDescriptor::kind(call_descriptor);
    let a_2 = CallDescriptor::tag(call_descriptor);
    let a_3 = CallDescriptor::get_input_type(call_descriptor, 0);
    let a_4 = CallDescriptor::get_input_location(call_descriptor, 0);
    let a_5 = CallDescriptor::properties(call_descriptor);
    let a_6 = CallDescriptor::callee_saved_registers(call_descriptor);
    let a_7 = CallDescriptor::callee_saved_fp_registers(call_descriptor);
    let a_8 = CallDescriptor::flags(call_descriptor);
    let a_9 = CallDescriptor::debug_name(call_descriptor);
    let a_10 = CallDescriptor::allocatable_registers(call_descriptor);
    let a_11 = if CallDescriptor::is_indirect_wasm_function_call(call_descriptor) {
        CallDescriptor::signature_hash(call_descriptor)
    } else {
        INVALID_WASM_SIGNATURE_HASH
    };
    Zone::make_call_descriptor_2(
        zone,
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
    zone: *mut Zone,
    call_descriptor: *const CallDescriptor,
) -> *mut CallDescriptor {
    replace_type_in_call_descriptor_with(zone, call_descriptor, 2, MachineType::Int64(), MachineType::Int32())
}

impl Linkage {
    pub unsafe fn compute_incoming(zone: *mut Zone, info: *mut OptimizedCompilationInfo) -> *mut CallDescriptor {
        rt::dcheck!(OptimizedCompilationInfo::is_optimizing(info) || OptimizedCompilationInfo::is_wasm(info));
        if !OptimizedCompilationInfo::closure(info).base.is_null() {
            // If we are compiling a JS function, use a JS call descriptor,
            // plus the receiver.
            rt::dcheck!(OptimizedCompilationInfo::has_bytecode_array(info));
            // DCHECK_EQ(info->closure() ->shared() ->internal_formal_parameter_count_with_receiver(),
            //     info->bytecode_array()->parameter_count());
            return Self::get_js_call_descriptor(
                zone,
                OptimizedCompilationInfo::is_osr(info),
                BytecodeArray::parameter_count(OptimizedCompilationInfo::bytecode_array(info).arrow().arrow()) as i32,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            );
        }
        // TODO(titzer): ?
        ptr::null_mut()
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
        zone: *mut Zone,
        function_id: FunctionId,
        parameter_count: i32,
        properties: Flags<OperatorProperty, u8>,
        mut flags: Flags<CallDescriptorFlag, u32>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> *mut CallDescriptor {
        let function = Runtime::function_for_id(function_id);
        let return_count = (*function).result_size as i32;
        let debug_name = (*function).name;
        if !*LazyDeoptOnThrow::to_ref(&raw const lazy_deopt_on_throw) && !Self::needs_frame_state_input(function_id) {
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
        (*descriptor).runtime_function_id = optional::from_value_ref(function_id);
        descriptor
    }

    /// |js_parameter_count| must include BuiltinArguments::NUM_EXTRA_ARGS and
    /// receiver.
    pub unsafe fn get_cpp_builtin_call_descriptor(
        zone: *mut Zone,
        js_parameter_count: i32,
        debug_name: *const i8,
        properties: Flags<OperatorProperty, u8>,
        flags: Flags<CallDescriptorFlag, u32>,
    ) -> *mut CallDescriptor {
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
        zone: *mut Zone,
        return_count: i32,
        stack_parameter_count: i32,
        debug_name: *const i8,
        properties: Flags<OperatorProperty, u8>,
        flags: Flags<CallDescriptorFlag, u32>,
        entrypoint_tag: CodeEntrypointTag,
    ) -> *mut CallDescriptor {
        let function_count: usize = 1;
        let num_args_count: usize = 1;
        let context_count: usize = 1;
        let parameter_count = function_count
            .wrapping_add(stack_parameter_count as usize)
            .wrapping_add(num_args_count)
            .wrapping_add(context_count);
        let mut locations =
            SignatureBuilder::<LocationSignature, LinkageLocation>::new(zone, return_count as usize, parameter_count);
        // Add returns.
        if locations.return_count > 0 {
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_return_location_signature(
                &raw mut locations,
                regloc(RETURN_REGISTER0, MachineType::AnyTagged()),
            );
        }
        if locations.return_count > 1 {
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_return_location_signature(
                &raw mut locations,
                regloc(RETURN_REGISTER1, MachineType::AnyTagged()),
            );
        }
        if locations.return_count > 2 {
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_return_location_signature(
                &raw mut locations,
                regloc(RETURN_REGISTER2, MachineType::AnyTagged()),
            );
        }
        // All parameters for the runtime function go on the stack.
        for i in 0..stack_parameter_count {
            // Convert [0..stack_param_count) to [-stack_param_count, 0) while also
            // reversing the order (argument #0 goes to sp[stack_param_count - 1]).
            let stack_slot = i - stack_parameter_count;
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                &raw mut locations,
                LinkageLocation::for_caller_frame_slot(stack_slot, MachineType::AnyTagged()),
            );
        }
        // Add runtime function itself.
        SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
            &raw mut locations,
            regloc(RUNTIME_CALL_FUNCTION_REGISTER, MachineType::Pointer()),
        );
        // Add runtime call argument count.
        SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
            &raw mut locations,
            regloc(RUNTIME_CALL_ARG_COUNT_REGISTER, MachineType::Int32()),
        );
        // Add context.
        SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
            &raw mut locations,
            regloc(CONTEXT_REGISTER, MachineType::AnyTagged()),
        );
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
        Zone::make_call_descriptor_2(
            zone,
            CallDescriptorKind::CallCodeObject,
            entrypoint_tag,
            target_type,
            target_loc,
            SignatureBuilder::get(&raw const locations),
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
        zone: *mut Zone,
        return_count: i32,
        stack_parameter_count: i32,
        debug_name: *const i8,
        properties: Flags<OperatorProperty, u8>,
        flags: Flags<CallDescriptorFlag, u32>,
        entrypoint_tag: CodeEntrypointTag,
    ) -> *mut CallDescriptor {
        let function_count: usize = 1;
        let num_args_count: usize = 1;
        let context_count: usize = 1;
        let parameter_count = function_count
            .wrapping_add(stack_parameter_count as usize)
            .wrapping_add(num_args_count)
            .wrapping_add(context_count);
        let mut locations =
            SignatureBuilder::<LocationSignature, LinkageLocation>::new(zone, return_count as usize, parameter_count);
        // Add returns.
        if locations.return_count > 0 {
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_return_location_signature(
                &raw mut locations,
                regloc(RETURN_REGISTER0, MachineType::AnyTagged()),
            );
        }
        if locations.return_count > 1 {
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_return_location_signature(
                &raw mut locations,
                regloc(RETURN_REGISTER1, MachineType::AnyTagged()),
            );
        }
        if locations.return_count > 2 {
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_return_location_signature(
                &raw mut locations,
                regloc(RETURN_REGISTER2, MachineType::AnyTagged()),
            );
        }
        // All parameters for the runtime function go on the stack.
        for i in 0..stack_parameter_count {
            // Convert [0..stack_param_count) to [-stack_param_count, 0) without
            // reversing the order (element #0 goes to sp[0]).
            let stack_slot = -i - 1;
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                &raw mut locations,
                LinkageLocation::for_caller_frame_slot(stack_slot, MachineType::AnyTagged()),
            );
        }
        // Add runtime function itself.
        SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
            &raw mut locations,
            regloc(RUNTIME_CALL_FUNCTION_REGISTER, MachineType::Pointer()),
        );
        // Add runtime call argument count.
        SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
            &raw mut locations,
            regloc(RUNTIME_CALL_ARG_COUNT_REGISTER, MachineType::Int32()),
        );
        // Add context.
        SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
            &raw mut locations,
            regloc(CONTEXT_REGISTER, MachineType::AnyTagged()),
        );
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
        Zone::make_call_descriptor_2(
            zone,
            CallDescriptorKind::CallCodeObject,
            entrypoint_tag,
            target_type,
            target_loc,
            SignatureBuilder::get(&raw const locations),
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
        zone: *mut Zone,
        is_osr: bool,
        js_parameter_count: i32,
        expected_parameter_count: u16,
        flags: Flags<CallDescriptorFlag, u32>,
        properties: Flags<OperatorProperty, u8>,
    ) -> *mut CallDescriptor {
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
        let mut locations =
            SignatureBuilder::<LocationSignature, LinkageLocation>::new(zone, return_count, parameter_count);
        // All JS calls have exactly one return value.
        SignatureBuilder::<LocationSignature, LinkageLocation>::add_return_location_signature(
            &raw mut locations,
            regloc(RETURN_REGISTER0, MachineType::AnyTagged()),
        );
        // All parameters to JS calls go on the stack.
        for i in 0..js_parameter_count {
            let spill_slot_index = -i - 1;
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                &raw mut locations,
                LinkageLocation::for_caller_frame_slot(spill_slot_index, MachineType::AnyTagged()),
            );
        }
        // Add JavaScript call new target value.
        SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
            &raw mut locations,
            regloc(JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER, MachineType::AnyTagged()),
        );
        // Add JavaScript call argument count.
        SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
            &raw mut locations,
            regloc(JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER, MachineType::Int32()),
        );
        // Add dispatch handle.
        SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
            &raw mut locations,
            regloc(JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, MachineType::Int32()),
        );
        // Add context.
        SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
            &raw mut locations,
            regloc(CONTEXT_REGISTER, MachineType::AnyTagged()),
        );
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
        Zone::make_call_descriptor_2(
            zone,
            descriptor_kind,
            JS_ENTRYPOINT_TAG,
            target_type,
            target_loc,
            SignatureBuilder::get(&raw const locations),
            js_parameter_count as usize,
            properties,
            NO_CALLEE_SAVED,
            NO_CALLEE_SAVED_FP,
            flags,
            c"js-call".as_ptr(),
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
        zone: *mut Zone,
        descriptor: *const CallInterfaceDescriptor,
        stack_parameter_count: i32,
        flags: Flags<CallDescriptorFlag, u32>,
        properties: Flags<OperatorProperty, u8>,
        stub_mode: StubCallMode,
    ) -> *mut CallDescriptor {
        let register_parameter_count = (*descriptor).get_register_parameter_count();
        let js_parameter_count = register_parameter_count.wrapping_add(stack_parameter_count);
        let context_count: i32 = if (*descriptor).has_context_parameter() { 1 } else { 0 };
        let parameter_count = js_parameter_count.wrapping_add(context_count) as usize;
        rt::dcheck!(stack_parameter_count >= (*descriptor).get_stack_parameter_count());
        let return_count = (*descriptor).get_return_count();
        let mut locations =
            SignatureBuilder::<LocationSignature, LinkageLocation>::new(zone, return_count as usize, parameter_count);
        // Add returns.
        for i in 0..return_count {
            let type_ = (*descriptor).get_return_type(i);
            if is_floating_point(type_.representation()) {
                let reg = (*descriptor).get_double_register_return(i);
                SignatureBuilder::<LocationSignature, LinkageLocation>::add_return_location_signature(
                    &raw mut locations,
                    regloc_xmm_register(reg, type_),
                );
            } else {
                let reg = (*descriptor).get_register_return(i);
                SignatureBuilder::<LocationSignature, LinkageLocation>::add_return_location_signature(
                    &raw mut locations,
                    regloc(reg, type_),
                );
            }
        }
        // Add parameters in registers and on the stack.
        // The first |register_parameter_count| parameters go in registers.
        for i in 0..register_parameter_count {
            let type_ = (*descriptor).get_parameter_type(i);
            if is_floating_point(type_.representation()) {
                let reg = (*descriptor).get_double_register_parameter(i);
                SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                    &raw mut locations,
                    regloc_xmm_register(reg, type_),
                );
            } else {
                let reg = (*descriptor).get_register_parameter(i);
                SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                    &raw mut locations,
                    regloc(reg, type_),
                );
            }
        }
        // The rest of the parameters go on the stack.
        let descriptor_parameter_count = (*descriptor).get_parameter_count();
        if matches!((*descriptor).get_stack_argument_order(), StackArgumentOrder::HighToLow) {
            for i in register_parameter_count..js_parameter_count {
                // Convert [0..stack_param_count) to [-stack_param_count, 0) while also
                // reversing the order (argument #0 goes to sp[stack_param_count - 1]).
                let stack_slot = i.wrapping_sub(register_parameter_count).wrapping_sub(stack_parameter_count);
                SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                    &raw mut locations,
                    LinkageLocation::for_caller_frame_slot(
                        stack_slot,
                        if i < descriptor_parameter_count {
                            (*descriptor).get_parameter_type(i)
                        } else {
                            MachineType::AnyTagged()
                        },
                    ),
                );
            }
        } else {
            rt::dcheck!(matches!((*descriptor).get_stack_argument_order(), StackArgumentOrder::LowToHigh));
            for i in register_parameter_count..js_parameter_count {
                // Convert [0..stack_param_count) to [-stack_param_count, 0) without
                // reversing the order (element #0 goes to sp[0]).
                let stack_slot = i.wrapping_sub(register_parameter_count).wrapping_neg().wrapping_sub(1);
                SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                    &raw mut locations,
                    LinkageLocation::for_caller_frame_slot(
                        stack_slot,
                        if i < descriptor_parameter_count {
                            (*descriptor).get_parameter_type(i)
                        } else {
                            MachineType::AnyTagged()
                        },
                    ),
                );
            }
        }
        // Add context.
        if context_count != 0 {
            SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                &raw mut locations,
                regloc(CONTEXT_REGISTER, MachineType::AnyTagged()),
            );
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
        let allocatable_registers = (*descriptor).allocatable_registers();
        let mut callee_saved_registers = NO_CALLEE_SAVED;
        if (*descriptor).callee_save_registers() {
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
        Zone::make_call_descriptor_2(
            zone,
            kind,
            (*descriptor).tag(),
            target_type,
            target_loc,
            SignatureBuilder::get(&raw const locations),
            stack_parameter_count as usize,
            properties,
            callee_saved_registers,
            NO_CALLEE_SAVED_FP,
            flags,
            CallInterfaceDescriptor::debug_name(descriptor),
            allocatable_registers,
            0,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }

    pub unsafe fn get_bytecode_dispatch_call_descriptor(
        zone: *mut Zone,
        descriptor: *const CallInterfaceDescriptor,
        stack_parameter_count: i32,
    ) -> *mut CallDescriptor {
        let register_parameter_count = (*descriptor).get_register_parameter_count();
        let parameter_count = register_parameter_count.wrapping_add(stack_parameter_count);
        rt::dcheck!((*descriptor).get_return_count() == 1);
        let mut locations =
            SignatureBuilder::<LocationSignature, LinkageLocation>::new(zone, 1, parameter_count as usize);
        SignatureBuilder::<LocationSignature, LinkageLocation>::add_return_location_signature(
            &raw mut locations,
            regloc(RETURN_REGISTER0, (*descriptor).get_return_type(0)),
        );
        // Add parameters in registers and on the stack.
        for i in 0..parameter_count {
            if i < register_parameter_count {
                // The first parameters go in registers.
                let reg = (*descriptor).get_register_parameter(i);
                let type_ = (*descriptor).get_parameter_type(i);
                SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                    &raw mut locations,
                    regloc(reg, type_),
                );
            } else {
                // The rest of the parameters go on the stack.
                let stack_slot = i.wrapping_sub(register_parameter_count).wrapping_sub(stack_parameter_count);
                SignatureBuilder::<LocationSignature, LinkageLocation>::add_param_location_signature(
                    &raw mut locations,
                    LinkageLocation::for_caller_frame_slot(stack_slot, MachineType::AnyTagged()),
                );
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
        let a = SignatureBuilder::get(&raw const locations);
        let a_2 = CallInterfaceDescriptor::debug_name(descriptor);
        Zone::make_call_descriptor_2(
            zone,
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
    pub unsafe fn get_osr_value_location(this: *const Self, index: i32) -> LinkageLocation {
        check!(CallDescriptor::is_js_function_call((*this).incoming), c"incoming_->IsJSFunctionCall()");
        let parameter_count_with_receiver = CallDescriptor::js_parameter_count((*this).incoming) as i32;
        let first_stack_slot = OsrHelper::first_stack_slot_index(parameter_count_with_receiver.wrapping_sub(1));
        if index == Self::OSR_CONTEXT_SPILL_SLOT_INDEX {
            let context_index = Self::get_js_call_context_param_index(parameter_count_with_receiver);
            Self::get_parameter_location(this, context_index)
        } else if index >= first_stack_slot {
            // Local variable stored in this (callee) stack.
            let spill_index =
                index.wrapping_sub(first_stack_slot).wrapping_add(StandardFrameConstants::FIXED_SLOT_COUNT);
            LinkageLocation::for_callee_frame_slot(spill_index, MachineType::AnyTagged())
        } else {
            // Parameter. Use the assigned location from the incoming call descriptor.
            Self::get_parameter_location(this, index)
        }
    }
}

#[inline]
pub unsafe fn is_tagged_reg(loc: LinkageLocation, reg: Register) -> bool {
    loc.is_register()
        && loc.as_register() == reg.base.code() as i32
        && matches!(loc.get_type().representation(), MachineRepresentation::TaggedPointer)
}

impl Linkage {
    pub unsafe fn parameter_has_secondary_location(this: *const Self, index: i32) -> bool {
        // TODO(titzer): this should be configurable, not call-type specific.
        if CallDescriptor::is_js_function_call((*this).incoming) {
            let loc = Self::get_parameter_location(this, index);
            return is_tagged_reg(loc, JS_FUNCTION_REGISTER) || is_tagged_reg(loc, CONTEXT_REGISTER);
        }
        if CallDescriptor::is_any_wasm_function_call((*this).incoming)
            || CallDescriptor::is_wasm_import_wrapper((*this).incoming)
            || CallDescriptor::is_wasm_capi_function((*this).incoming)
        {
            let loc = Self::get_parameter_location(this, index);
            return is_tagged_reg(loc, WASM_IMPLICIT_ARG_REGISTER);
        }
        false
    }

    pub unsafe fn get_parameter_secondary_location(this: *const Self, index: i32) -> LinkageLocation {
        // TODO(titzer): these constants are necessary due to offset/slot# mismatch
        rt::dcheck!(Self::parameter_has_secondary_location(this, index));
        let loc = Self::get_parameter_location(this, index);
        // TODO(titzer): this should be configurable, not call-type specific.
        if CallDescriptor::is_js_function_call((*this).incoming) {
            if is_tagged_reg(loc, JS_FUNCTION_REGISTER) {
                return LinkageLocation::for_callee_frame_slot(JS_FUNCTION_SLOT, MachineType::AnyTagged());
            } else {
                rt::dcheck!(is_tagged_reg(loc, CONTEXT_REGISTER));
                return LinkageLocation::for_callee_frame_slot(JS_CONTEXT_SLOT, MachineType::AnyTagged());
            }
        }
        if CallDescriptor::is_any_wasm_function_call((*this).incoming)
            || CallDescriptor::is_wasm_import_wrapper((*this).incoming)
            || CallDescriptor::is_wasm_capi_function((*this).incoming)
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
