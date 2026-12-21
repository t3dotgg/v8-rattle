// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-compiler-definitions.cc, src/compiler/wasm-compiler-definitions.h

use std::marker::PhantomData;
use crate::builtin_definitions::builtin;
use crate::lib::array::array;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{HashValueWithValue, hash_combine_with_3_args};
use crate::src::base::logging::unreachable;
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::EnforceBoundsCheck;
use crate::src::codegen::interface_descriptors::{StaticCallInterfaceDescriptor, WasmFXResumeDescriptor};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{LocationSignature, Signature, SignatureBuilder};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{INVALID_WASM_SIGNATURE_HASH, kDontAdaptArgumentsSentinel};
use crate::src::compiler::common_operator::{TrapId, trap_id};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, CallDescriptorKind};
use crate::src::compiler::operator::{OpShl, OperatorProperty};
use crate::src::compiler::turboshaft::operations::EqWithLhs;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::sandbox::code_entrypoint_tag::{INVALID_ENTRYPOINT_TAG, WASM_ENTRYPOINT_TAG};
use crate::src::wasm::signature_hashing;
use crate::src::wasm::compilation_environment::WireBytesStorage;
use crate::src::wasm::signature_hashing::SignatureHasher;
use crate::src::wasm::value_type::{HeapType, ValueType};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_opcodes::TrapReason;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SubtypeCheckExactness {
    MayBeSubtype,
    ExactMatchOnly,
    ExactMatchLastSupertype,
}

#[inline(always)]
pub unsafe fn print_subtype_check_exactness(os: Ptr<ostream>, exactness: SubtypeCheckExactness) -> Ptr<ostream> {
    match exactness {
        SubtypeCheckExactness::MayBeSubtype => print_str(os, c"kMayBeSubtype".p()),
        SubtypeCheckExactness::ExactMatchOnly => print_str(os, c"kExactMatchOnly".p()),
        SubtypeCheckExactness::ExactMatchLastSupertype => print_str(os, c"kExactMatchLastSupertype".p()),
    }
}

/// If {to} is nullable, it means that null passes the check.
/// {from} may change in compiler optimization passes as the object's type gets
/// narrowed.
/// TODO(12166): Add modules if we have cross-module inlining.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypeCheckConfig {
    pub from: ValueType,
    pub to: ValueType,
    pub exactness: SubtypeCheckExactness,
}

#[inline]
pub unsafe fn eq(p1: WasmTypeCheckConfig, p2: WasmTypeCheckConfig) -> bool {
    p1.from.eq(p2.from) && (p1.to.eq(p2.to) && p1.exactness == p2.exactness)
}

rt::forward!(WasmTypeCheckConfig as EqWithLhs: eq(p1: Self, p2: Self) -> bool = eq);

#[inline(always)]
pub unsafe fn print_wasm_type_check_config(os: Ptr<ostream>, p: Ptr<WasmTypeCheckConfig>) -> Ptr<ostream> {
    rt::object!(string, t = p.from.name());
    let a = print_str(print_string(os, t), c" -> ".p());
    rt::object!(string, t_2 = p.to.name());
    print_subtype_check_exactness(print_str(print_string(a, t_2), c" @".p()), p.exactness)
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<WasmTypeCheckConfig>>: op_shl(os: Self, p: Ptr<WasmTypeCheckConfig>) -> Self = print_wasm_type_check_config);

#[inline(always)]
pub unsafe fn hash_value(p: Ptr<WasmTypeCheckConfig>) -> usize {
    hash_combine_with_3_args(p.from.raw_bit_field(), Ptr::to(&mut p.to.raw_bit_field()), p.exactness.p())
}

rt::forward!(Ptr<WasmTypeCheckConfig> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value);

pub const CHAR_WIDTH_BAILOUT_SENTINEL: i32 = 3;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NullCheckStrategy {
    Explicit,
    TrapHandler,
}

pub const NEEDS_BOUNDS_CHECK: EnforceBoundsCheck = EnforceBoundsCheck { value: true, _of: PhantomData };

pub const CAN_OMIT_BOUNDS_CHECK: EnforceBoundsCheck = EnforceBoundsCheck { value: false, _of: PhantomData };

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BoundsCheckResult {
    /// Dynamically checked (using 1-2 conditional branches).
    DynamicallyChecked,
    /// OOB handled via the trap handler.
    TrapHandler,
    /// Statically known to be in bounds.
    InBounds,
}

impl CheckForNull {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::WithNullCheck as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CheckForNull {
    WithoutNullCheck,
    WithNullCheck,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmCallKind {
    WasmFunction,
    WasmIndirectFunction,
    WasmImportWrapper,
    WasmCapiFunction,
    WasmContinuation,
}

pub unsafe fn build_locations<T: Copy>(
    zone: Ptr<Zone>,
    sig: Ptr<Signature<T>>,
    extra_callable_param: bool,
    parameter_slots: Ptr<i32>,
    return_slots: Ptr<i32>,
) -> Ptr<LocationSignature>
where
    Ptr<Signature<T>>: IterateSignatureImpl,
{
    let extra_params: i32 = if extra_callable_param { 2 } else { 1 };
    let mut locations = SignatureBuilder::<LocationSignature, LinkageLocation>::new(
        zone,
        sig.return_count(),
        sig.parameter_count().wrapping_add(extra_params as usize),
    );
    // untagged_parameter_slots
    // untagged_return_slots
    <Ptr<Signature<T>> as IterateSignatureImpl>::iterate_signature_impl(
        sig,
        extra_callable_param,
        locations.p(),
        Ptr::null(),
        parameter_slots,
        Ptr::null(),
        return_slots,
    );
    locations.get()
}

pub trait IterateSignatureImpl: Sized {
    unsafe fn iterate_signature_impl(
        sig: Self,
        extra_callable_param: bool,
        locations: Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>,
        untagged_parameter_slots: Ptr<i32>,
        total_parameter_slots: Ptr<i32>,
        untagged_return_slots: Ptr<i32>,
        total_return_slots: Ptr<i32>,
    );
}

pub unsafe fn get_exactness(module: Ptr<WasmModule>, target: HeapType) -> SubtypeCheckExactness {
    // For exact target types, an exact match is needed for correctness;
    // for final target types, it's a performance optimization.
    // For types with custom descriptors, we need to look at their immediate
    // supertype instead of the object's map.
    // See Liftoff's {subtype_check()} for detailed explanation.
    if !target.has_index() {
        rt::dcheck!(!target.base.is_exact()); // The spec only allows exact index types.
        return SubtypeCheckExactness::MayBeSubtype;
    }
    let type_ = module.type_(target.ref_index());
    if type_.is_final || target.is_exact() {
        return if type_.has_descriptor() {
            SubtypeCheckExactness::ExactMatchLastSupertype
        } else {
            SubtypeCheckExactness::ExactMatchOnly
        };
    }
    SubtypeCheckExactness::MayBeSubtype
}

pub unsafe fn get_debug_name(
    zone: Ptr<Zone>,
    module: Ptr<WasmModule>,
    wire_bytes: Ptr<WireBytesStorage>,
    index: i32,
) -> string_view {
    let module_bytes = wire_bytes.get_module_bytes();
    // V8_ENABLE_WASM_SIMD256_REVEC
    if module_bytes.base.has_value_2()
        && (V8_FLAGS.trace_turbo.to_value()
            || V8_FLAGS.trace_turbo_scheduled.to_value()
            || V8_FLAGS.trace_turbo_graph.to_value()
            || V8_FLAGS.print_wasm_code.to_value()
            || V8_FLAGS.trace_wasm_revectorize.to_value())
    {
        let name = module.lazily_generated_names.lookup_function_name(*module_bytes.value_mut_2(), index as u32);
        if !name.is_empty() {
            let name_len = name.length() as i32;
            let index_name = zone.allocate_array::<i8>(name_len as usize);
            rt::memcpy(
                index_name.cast::<rt::c_void>(),
                module_bytes.arrow_mut_2().start().offset(name.offset() as isize).cast::<rt::c_void>(),
                name_len as usize,
            );
            return string_view::with_value(index_name, name_len as usize);
        }
    }
    rt::local!(name_vector, array<i8, 24>);
    let name_len = snprintf(span::from_array_mut(name_vector), c"wasm-function#%d".p(), rt::va!(index));
    // DCHECK(name_len > 0 && static_cast<size_t>(name_len) < name_vector.size());
    let index_name = zone.allocate_array::<i8>(name_len as usize);
    rt::memcpy(index_name.cast::<rt::c_void>(), name_vector.data_mut().cast::<rt::c_void>(), name_len as usize);
    string_view::with_value(index_name, name_len as usize)
}

pub unsafe fn get_trap_id_for_trap(reason: TrapReason) -> TrapId {
    match reason {
        TrapReason::TrapUnreachable => {
            const { assert!(trap_id::TRAP_UNREACHABLE == builtin::ThrowWasmTrapUnreachable, "trap id mismatch") };
            trap_id::TRAP_UNREACHABLE
        }
        TrapReason::TrapMemOutOfBounds => {
            const { assert!(trap_id::TRAP_MEM_OUT_OF_BOUNDS == builtin::ThrowWasmTrapMemOutOfBounds, "trap id mismatch") };
            trap_id::TRAP_MEM_OUT_OF_BOUNDS
        }
        TrapReason::TrapUnalignedAccess => {
            const { assert!(trap_id::TRAP_UNALIGNED_ACCESS == builtin::ThrowWasmTrapUnalignedAccess, "trap id mismatch") };
            trap_id::TRAP_UNALIGNED_ACCESS
        }
        TrapReason::TrapDivByZero => {
            const { assert!(trap_id::TRAP_DIV_BY_ZERO == builtin::ThrowWasmTrapDivByZero, "trap id mismatch") };
            trap_id::TRAP_DIV_BY_ZERO
        }
        TrapReason::TrapDivUnrepresentable => {
            const {
                assert!(
                    trap_id::TRAP_DIV_UNREPRESENTABLE == builtin::ThrowWasmTrapDivUnrepresentable,
                    "trap id mismatch"
                )
            };
            trap_id::TRAP_DIV_UNREPRESENTABLE
        }
        TrapReason::TrapRemByZero => {
            const { assert!(trap_id::TRAP_REM_BY_ZERO == builtin::ThrowWasmTrapRemByZero, "trap id mismatch") };
            trap_id::TRAP_REM_BY_ZERO
        }
        TrapReason::TrapFloatUnrepresentable => {
            const {
                assert!(
                    trap_id::TRAP_FLOAT_UNREPRESENTABLE == builtin::ThrowWasmTrapFloatUnrepresentable,
                    "trap id mismatch"
                )
            };
            trap_id::TRAP_FLOAT_UNREPRESENTABLE
        }
        TrapReason::TrapNullFunc => {
            const { assert!(trap_id::TRAP_NULL_FUNC == builtin::ThrowWasmTrapNullFunc, "trap id mismatch") };
            trap_id::TRAP_NULL_FUNC
        }
        TrapReason::TrapFuncSigMismatch => {
            const { assert!(trap_id::TRAP_FUNC_SIG_MISMATCH == builtin::ThrowWasmTrapFuncSigMismatch, "trap id mismatch") };
            trap_id::TRAP_FUNC_SIG_MISMATCH
        }
        TrapReason::TrapDataSegmentOutOfBounds => {
            const {
                assert!(
                    trap_id::TRAP_DATA_SEGMENT_OUT_OF_BOUNDS == builtin::ThrowWasmTrapDataSegmentOutOfBounds,
                    "trap id mismatch"
                )
            };
            trap_id::TRAP_DATA_SEGMENT_OUT_OF_BOUNDS
        }
        TrapReason::TrapElementSegmentOutOfBounds => {
            const {
                assert!(
                    trap_id::TRAP_ELEMENT_SEGMENT_OUT_OF_BOUNDS == builtin::ThrowWasmTrapElementSegmentOutOfBounds,
                    "trap id mismatch"
                )
            };
            trap_id::TRAP_ELEMENT_SEGMENT_OUT_OF_BOUNDS
        }
        TrapReason::TrapTableOutOfBounds => {
            const {
                assert!(trap_id::TRAP_TABLE_OUT_OF_BOUNDS == builtin::ThrowWasmTrapTableOutOfBounds, "trap id mismatch")
            };
            trap_id::TRAP_TABLE_OUT_OF_BOUNDS
        }
        TrapReason::TrapRethrowNull => {
            const { assert!(trap_id::TRAP_RETHROW_NULL == builtin::ThrowWasmTrapRethrowNull, "trap id mismatch") };
            trap_id::TRAP_RETHROW_NULL
        }
        TrapReason::TrapNullDereference => {
            const { assert!(trap_id::TRAP_NULL_DEREFERENCE == builtin::ThrowWasmTrapNullDereference, "trap id mismatch") };
            trap_id::TRAP_NULL_DEREFERENCE
        }
        TrapReason::TrapIllegalCast => {
            const { assert!(trap_id::TRAP_ILLEGAL_CAST == builtin::ThrowWasmTrapIllegalCast, "trap id mismatch") };
            trap_id::TRAP_ILLEGAL_CAST
        }
        TrapReason::TrapArrayOutOfBounds => {
            const {
                assert!(trap_id::TRAP_ARRAY_OUT_OF_BOUNDS == builtin::ThrowWasmTrapArrayOutOfBounds, "trap id mismatch")
            };
            trap_id::TRAP_ARRAY_OUT_OF_BOUNDS
        }
        TrapReason::TrapArrayTooLarge => {
            const { assert!(trap_id::TRAP_ARRAY_TOO_LARGE == builtin::ThrowWasmTrapArrayTooLarge, "trap id mismatch") };
            trap_id::TRAP_ARRAY_TOO_LARGE
        }
        TrapReason::TrapResume => {
            const { assert!(trap_id::TRAP_RESUME == builtin::ThrowWasmTrapResume, "trap id mismatch") };
            trap_id::TRAP_RESUME
        }
        TrapReason::TrapSuspend => {
            const { assert!(trap_id::TRAP_SUSPEND == builtin::ThrowWasmTrapSuspend, "trap id mismatch") };
            trap_id::TRAP_SUSPEND
        }
        TrapReason::TrapSwitch => {
            const { assert!(trap_id::TRAP_SWITCH == builtin::ThrowWasmTrapSwitch, "trap id mismatch") };
            trap_id::TRAP_SWITCH
        }
        TrapReason::TrapStringOffsetOutOfBounds => {
            const {
                assert!(
                    trap_id::TRAP_STRING_OFFSET_OUT_OF_BOUNDS == builtin::ThrowWasmTrapStringOffsetOutOfBounds,
                    "trap id mismatch"
                )
            };
            trap_id::TRAP_STRING_OFFSET_OUT_OF_BOUNDS
        }
        _ => unreachable!(),
    }
}

pub unsafe fn get_continuation_resume_descriptor(zone: Ptr<Zone>) -> Ptr<CallDescriptor> {
    let target_type = MachineType::Pointer();
    let target_loc = LinkageLocation::for_any_register(target_type);
    // TODO(thibaudm): Add support for arguments and return values.
    let locations = SignatureBuilder::<LocationSignature, LinkageLocation>::new(zone, 0, 2);
    // The WasmFXResume builtin just forwards its register arguments (the stack
    // pointer and the argument buffer) to the target stack, so expect them to be
    // in the same registers on stack entry:
    locations.add_param_location_signature(LinkageLocation::for_register(
        StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_3(0).code() as i32,
        MachineType::Pointer(),
    ));
    locations.add_param_location_signature(LinkageLocation::for_register(
        StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_3(1).code() as i32,
        MachineType::Pointer(),
    ));
    let callee_save_registers = RegListBase::<Register>::new();
    let callee_save_fp_registers = RegListBase::<XMMRegister>::new();
    // --
    // kind
    // tag
    // TODO(thibaudm): Use the CPT.
    // target MachineType
    // target location
    // location_sig
    // parameter slot count
    // callee-saved registers
    // callee-saved fp regs
    // debug name
    // allocatable registers
    // return slot count
    // signature hash
    zone.make_call_descriptor(
        CallDescriptorKind::ResumeWasmContinuation,
        INVALID_ENTRYPOINT_TAG,
        target_type,
        target_loc,
        locations.get(),
        0,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(
            /* properties */ OperatorProperty::NoProperties,
        ),
        callee_save_registers,
        callee_save_fp_registers,
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(/* flags */ CallDescriptorFlag::NoFlags),
        c"wasm-resume".p(),
        RegListBase::new(),
        0,
        0,
        kDontAdaptArgumentsSentinel,
    )
}

/// General code uses the above configuration data.
pub unsafe fn get_wasm_call_descriptor<T: Copy>(
    zone: Ptr<Zone>,
    fsig: Ptr<Signature<T>>,
    call_kind: WasmCallKind,
    need_frame_state: bool,
) -> Ptr<CallDescriptor>
where
    Ptr<Signature<T>>: IterateSignatureImpl + signature_hashing::IterateSignatureImpl,
{
    if matches!(call_kind, WasmCallKind::WasmContinuation) {
        return get_continuation_resume_descriptor(zone);
    }
    // The extra here is to accommodate the instance object as first parameter
    // and, when specified, the additional callable.
    let extra_callable_param = matches!(call_kind, WasmCallKind::WasmImportWrapper | WasmCallKind::WasmCapiFunction);
    let mut parameter_slots: i32 = 0;
    let mut return_slots: i32 = 0;
    let location_sig = build_locations(zone, fsig, extra_callable_param, parameter_slots.p(), return_slots.p());
    let callee_save_registers = RegListBase::<Register>::new();
    let callee_save_fp_registers = RegListBase::<XMMRegister>::new();
    // The target for wasm calls is always a code object.
    let target_type = MachineType::Pointer();
    let target_loc = LinkageLocation::for_any_register(target_type);
    let mut descriptor_kind = CallDescriptorKind::CallCodeObject;
    let mut signature_hash = INVALID_WASM_SIGNATURE_HASH;
    match call_kind {
        WasmCallKind::WasmFunction => {
            descriptor_kind = CallDescriptorKind::CallWasmFunction;
        }
        WasmCallKind::WasmIndirectFunction => {
            descriptor_kind = CallDescriptorKind::CallWasmFunctionIndirect;
            signature_hash = SignatureHasher::hash(fsig);
        }
        WasmCallKind::WasmImportWrapper => {
            descriptor_kind = CallDescriptorKind::CallWasmImportWrapper;
        }
        WasmCallKind::WasmCapiFunction => {
            descriptor_kind = CallDescriptorKind::CallWasmCapiFunction;
        }
        WasmCallKind::WasmContinuation => {
            // Already handled.
            unreachable!();
        }
    }
    let flags = <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if need_frame_state {
        CallDescriptorFlag::NeedsFrameState
    } else {
        CallDescriptorFlag::NoFlags
    });
    // --
    // kind
    // tag
    // target MachineType
    // target location
    // location_sig
    // parameter slot count
    // callee-saved registers
    // callee-saved fp regs
    // flags
    // debug name
    // allocatable registers
    // return slot count
    zone.make_call_descriptor(
        descriptor_kind,
        WASM_ENTRYPOINT_TAG,
        target_type,
        target_loc,
        location_sig,
        parameter_slots as usize,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(
            /* properties */ OperatorProperty::NoProperties,
        ),
        callee_save_registers,
        callee_save_fp_registers,
        flags,
        c"wasm-call".p(),
        RegListBase::new(),
        return_slots as usize,
        signature_hash,
        kDontAdaptArgumentsSentinel,
    )
}

pub unsafe fn print_check_for_null(os: Ptr<ostream>, null_check: CheckForNull) -> Ptr<ostream> {
    print_str(
        os,
        if matches!(null_check, CheckForNull::WithoutNullCheck) { c"no null check".p() } else { c"null check".p() },
    )
}

rt::forward!(Ptr<ostream> as OpShl<CheckForNull>: op_shl(os: Self, null_check: CheckForNull) -> Self = print_check_for_null);
