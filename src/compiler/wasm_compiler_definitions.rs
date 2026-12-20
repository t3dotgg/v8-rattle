// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-compiler-definitions.cc, src/compiler/wasm-compiler-definitions.h

use crate::builtin_definitions::builtin;
use crate::lib::array::array;
use crate::lib::optional::{OptionalStorageBaseModuleWireBytes, optional};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::EnforceBoundsCheckTag;
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::hash_combine_5;
use crate::src::base::logging::unreachable;
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::external_reference::Eq;
use crate::src::codegen::interface_descriptors::{StaticCallInterfaceDescriptor, WasmFXResumeDescriptor};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{Signature, SignatureBuilderLocationSignature};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{INVALID_WASM_SIGNATURE_HASH, kDontAdaptArgumentsSentinel};
use crate::src::compiler::common_operator::{HashValue, TrapId, trap_id};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, CallDescriptorKind};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::sandbox::code_entrypoint_tag::{INVALID_ENTRYPOINT_TAG, WASM_ENTRYPOINT_TAG};
use crate::src::wasm::compilation_environment::{WireBytesStorage, WireBytesStorageVtable};
use crate::src::wasm::signature_hashing::{IterateSignatureImpl, SignatureHasher};
use crate::src::wasm::value_type::{HeapType, ValueType, ValueTypeBase};
use crate::src::wasm::wasm_module::{LazilyGeneratedNames, ModuleWireBytes, TypeDefinition, WasmModule};
use crate::src::wasm::wasm_opcodes::TrapReason;
use crate::src::zone::zone::Zone;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SubtypeCheckExactness {
    MayBeSubtype,
    ExactMatchOnly,
    ExactMatchLastSupertype,
}

#[inline(always)]
pub unsafe fn print_subtype_check_exactness(
    os: *mut basic_ostream,
    exactness: SubtypeCheckExactness,
) -> *mut basic_ostream {
    match exactness {
        SubtypeCheckExactness::MayBeSubtype => print_str(os, c"kMayBeSubtype".as_ptr()),
        SubtypeCheckExactness::ExactMatchOnly => print_str(os, c"kExactMatchOnly".as_ptr()),
        SubtypeCheckExactness::ExactMatchLastSupertype => print_str(os, c"kExactMatchLastSupertype".as_ptr()),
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

impl Eq for WasmTypeCheckConfig {
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: Self) -> bool { eq(p1, p2) }
}

#[inline(always)]
pub unsafe fn print_wasm_type_check_config(
    os: *mut basic_ostream,
    p: *const WasmTypeCheckConfig,
) -> *mut basic_ostream {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    ValueTypeBase::name(t.p(), &raw const (*p).from.base);
    print_subtype_check_exactness(
        print_str(
            print_string(print_str(print_string(os, t.live()), c" -> ".as_ptr()), {
                ValueTypeBase::name(t_2.p(), &raw const (*p).to.base);
                t_2.live()
            }),
            c" @".as_ptr(),
        ),
        (*p).exactness,
    )
}

impl PrintOpcode<*const WasmTypeCheckConfig> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, p: *const WasmTypeCheckConfig) -> Self { print_wasm_type_check_config(os, p) }
}

#[inline(always)]
pub unsafe fn hash_value(p: *const WasmTypeCheckConfig) -> usize {
    hash_combine_5::<u32, u32, SubtypeCheckExactness, SubtypeCheckExactness>(
        (*p).from.base.raw_bit_field(),
        &(*p).to.base.raw_bit_field(),
        &raw const (*p).exactness,
    )
}

impl HashValue for *const WasmTypeCheckConfig {
    #[inline(always)]
    unsafe fn hash_value(p: Self) -> usize { hash_value(p) }
}

pub const CHAR_WIDTH_BAILOUT_SENTINEL: i32 = 3;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NullCheckStrategy {
    Explicit,
    TrapHandler,
}

pub const NEEDS_BOUNDS_CHECK: StrongAlias<EnforceBoundsCheckTag, bool> =
    StrongAlias::<EnforceBoundsCheckTag, bool> { value: true, _of: std::marker::PhantomData };

pub const CAN_OMIT_BOUNDS_CHECK: StrongAlias<EnforceBoundsCheckTag, bool> =
    StrongAlias::<EnforceBoundsCheckTag, bool> { value: false, _of: std::marker::PhantomData };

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
    pub const fn check_for_null(number: u8) -> Self {
        if !matches!(number, 0..=1) {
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
    zone: *mut Zone,
    sig: *const Signature<T>,
    extra_callable_param: bool,
    parameter_slots: *mut i32,
    return_slots: *mut i32,
) -> *mut Signature<LinkageLocation>
where
    *const Signature<T>: IterateSignatureImpl<SignatureBuilderLocationSignature>,
{
    let extra_params: i32 = if extra_callable_param { 2 } else { 1 };
    let mut locations = SignatureBuilderLocationSignature::new(
        zone,
        Signature::<T>::return_count(sig),
        Signature::<T>::parameter_count(sig).wrapping_add(extra_params as usize),
    );
    // untagged_parameter_slots
    // untagged_return_slots
    <*const Signature<T> as IterateSignatureImpl<SignatureBuilderLocationSignature>>::iterate_signature_impl(
        sig,
        extra_callable_param,
        &raw mut locations,
        std::ptr::null_mut::<i32>(),
        parameter_slots,
        std::ptr::null_mut::<i32>(),
        return_slots,
    );
    SignatureBuilderLocationSignature::get(&raw const locations)
}

pub unsafe fn get_exactness(module: *const WasmModule, target: HeapType) -> SubtypeCheckExactness {
    // For exact target types, an exact match is needed for correctness;
    // for final target types, it's a performance optimization.
    // For types with custom descriptors, we need to look at their immediate
    // supertype instead of the object's map.
    // See Liftoff's {subtype_check()} for detailed explanation.
    if !target.base.has_index() {
        return SubtypeCheckExactness::MayBeSubtype;
    }
    let type_ = WasmModule::type_(module, target.ref_index());
    if (*type_).is_final || target.base.is_exact() {
        return if TypeDefinition::has_descriptor(type_) {
            SubtypeCheckExactness::ExactMatchLastSupertype
        } else {
            SubtypeCheckExactness::ExactMatchOnly
        };
    }
    SubtypeCheckExactness::MayBeSubtype
}

pub unsafe fn get_debug_name(
    zone: *mut Zone,
    module: *const WasmModule,
    wire_bytes: *const WireBytesStorage,
    index: i32,
) -> basic_string_view<i8, CharTraitsI8> {
    let mut module_bytes: optional<ModuleWireBytes> =
        ((**(wire_bytes as *const *const WireBytesStorageVtable)).get_module_bytes)(wire_bytes);
    // V8_ENABLE_WASM_SIMD256_REVEC
    if OptionalStorageBaseModuleWireBytes::has_value_3(&raw const module_bytes.base.base.base.base.base)
        && ((*V8_FLAGS.p()).trace_turbo.to_bool()
            || (*V8_FLAGS.p()).trace_turbo_scheduled.to_bool()
            || (*V8_FLAGS.p()).trace_turbo_graph.to_bool()
            || (*V8_FLAGS.p()).print_wasm_code.to_bool()
            || (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool())
    {
        let name = LazilyGeneratedNames::lookup_function_name(
            &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
            *optional::<ModuleWireBytes>::value_mut_2(&raw mut module_bytes),
            index as u32,
        );
        if !name.is_empty() {
            let name_len = name.length() as i32;
            let index_name = Zone::allocate_array_2::<i8>(zone, name_len as usize);
            rt::memcpy(
                index_name as *mut rt::c_void,
                (*optional::<ModuleWireBytes>::arrow_mut(&raw mut module_bytes)).start().offset(name.offset() as isize)
                    as *const rt::c_void,
                name_len as usize,
            );
            return basic_string_view::with_s(index_name, name_len as usize);
        }
    }
    rt::local!(name_vector, array<i8, 24>);
    let name_len = sn_print_f(
        <span<i8>>::from_array::<array<i8, 24>, 24>(name_vector),
        c"wasm-function#%d".as_ptr(),
        rt::va!(index),
    );
    let index_name = Zone::allocate_array_2::<i8>(zone, name_len as usize);
    rt::memcpy(
        index_name as *mut rt::c_void,
        array::<i8, 24>::data(name_vector) as *const rt::c_void,
        name_len as usize,
    );
    basic_string_view::with_s(index_name, name_len as usize)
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

pub unsafe fn get_continuation_resume_descriptor(zone: *mut Zone) -> *mut CallDescriptor {
    let target_type = MachineType::Pointer();
    let target_loc = LinkageLocation::for_any_register(target_type);
    // TODO(thibaudm): Add support for arguments and return values.
    let mut locations = SignatureBuilderLocationSignature::new(zone, 0, 2);
    // The WasmFXResume builtin just forwards its register arguments (the stack
    // pointer and the argument buffer) to the target stack, so expect them to be
    // in the same registers on stack entry:
    SignatureBuilderLocationSignature::add_param_location_signature(
        &raw mut locations,
        LinkageLocation::for_register(
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_2(0).base.code() as i32,
            MachineType::Pointer(),
        ),
    );
    SignatureBuilderLocationSignature::add_param_location_signature(
        &raw mut locations,
        LinkageLocation::for_register(
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_2(1).base.code() as i32,
            MachineType::Pointer(),
        ),
    );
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
    Zone::make_call_descriptor_2(
        zone,
        CallDescriptorKind::ResumeWasmContinuation,
        INVALID_ENTRYPOINT_TAG,
        target_type,
        target_loc,
        SignatureBuilderLocationSignature::get(&raw const locations),
        0,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(
            /* properties */ OperatorProperty::NoProperties,
        ),
        callee_save_registers,
        callee_save_fp_registers,
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(/* flags */ CallDescriptorFlag::NoFlags),
        c"wasm-resume".as_ptr(),
        RegListBase::<Register>::new(),
        0,
        0,
        kDontAdaptArgumentsSentinel,
    )
}

/// General code uses the above configuration data.
pub unsafe fn get_wasm_call_descriptor<T: Copy>(
    zone: *mut Zone,
    fsig: *const Signature<T>,
    call_kind: WasmCallKind,
    need_frame_state: bool,
) -> *mut CallDescriptor
where
    *const Signature<T>:
        IterateSignatureImpl<SignatureBuilderLocationSignature> + IterateSignatureImpl<SignatureHasher>,
{
    if matches!(call_kind, WasmCallKind::WasmContinuation) {
        return get_continuation_resume_descriptor(zone);
    }
    // The extra here is to accommodate the instance object as first parameter
    // and, when specified, the additional callable.
    let extra_callable_param = matches!(call_kind, WasmCallKind::WasmImportWrapper | WasmCallKind::WasmCapiFunction);
    let mut parameter_slots: i32 = 0;
    let mut return_slots: i32 = 0;
    let location_sig =
        build_locations::<T>(zone, fsig, extra_callable_param, &raw mut parameter_slots, &raw mut return_slots);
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
            signature_hash = SignatureHasher::hash::<Signature<T>>(fsig);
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
    Zone::make_call_descriptor_2(
        zone,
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
        c"wasm-call".as_ptr(),
        RegListBase::<Register>::new(),
        return_slots as usize,
        signature_hash,
        kDontAdaptArgumentsSentinel,
    )
}

pub unsafe fn print_check_for_null(os: *mut basic_ostream, null_check: CheckForNull) -> *mut basic_ostream {
    print_str(
        os,
        if matches!(null_check, CheckForNull::WithoutNullCheck) {
            c"no null check".as_ptr()
        } else {
            c"null check".as_ptr()
        },
    )
}

impl PrintOpcode<CheckForNull> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, null_check: CheckForNull) -> Self { print_check_for_null(os, null_check) }
}
