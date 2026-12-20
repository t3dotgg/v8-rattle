// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-compiler-definitions.cc, src/compiler/wasm-compiler-definitions.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __optional_storage_base_ModuleWireBytes};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::EnforceBoundsCheckTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::interface_descriptors::{StaticCallInterfaceDescriptor, WasmFXResumeDescriptor};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{Signature, SignatureBuilder_8166};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{kDontAdaptArgumentsSentinel, kInvalidWasmSignatureHash};
use crate::src::compiler::common_operator::{TrapId, trap_id};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptor_Kind};
use crate::src::compiler::operator::Operator;
use crate::src::copies::base::hashing::hash_combine_u32_u32_SubtypeCheckExactness;
use crate::src::flags::flags::v8_flags;
use crate::src::sandbox::code_entrypoint_tag::{kInvalidEntrypointTag, kWasmEntrypointTag};
use crate::src::wasm::compilation_environment::{WireBytesStorage, WireBytesStorage_vtable};
use crate::src::wasm::signature_hashing::{
    IterateSignatureImpl_029c, IterateSignatureImpl_32dc, IterateSignatureImpl_c043, SignatureHasher,
};
use crate::src::wasm::value_type::{CanonicalValueType, HeapType, ValueType, ValueTypeBase};
use crate::src::wasm::wasm_module::{LazilyGeneratedNames, ModuleWireBytes, TypeDefinition, WasmModule};
use crate::src::wasm::wasm_opcodes::{
    TrapReason, kTrapArrayOutOfBounds, kTrapArrayTooLarge, kTrapDataSegmentOutOfBounds, kTrapDivByZero,
    kTrapDivUnrepresentable, kTrapElementSegmentOutOfBounds, kTrapFloatUnrepresentable, kTrapFuncSigMismatch,
    kTrapIllegalCast, kTrapMemOutOfBounds, kTrapNullDereference, kTrapNullFunc, kTrapRemByZero, kTrapResume,
    kTrapRethrowNull, kTrapStringOffsetOutOfBounds, kTrapSuspend, kTrapSwitch, kTrapTableOutOfBounds,
    kTrapUnalignedAccess, kTrapUnreachable,
};
use crate::src::zone::zone::Zone;

pub unsafe fn GetExactness(module: *const WasmModule, target: HeapType) -> SubtypeCheckExactness {
    // For exact target types, an exact match is needed for correctness;
    // for final target types, it's a performance optimization.
    // For types with custom descriptors, we need to look at their immediate
    // supertype instead of the object's map.
    // See Liftoff's {SubtypeCheck()} for detailed explanation.
    if !target.base.has_index() {
        return kMayBeSubtype;
    }
    let type_ = WasmModule::type_(module, target.ref_index());
    if (*type_).is_final || target.base.is_exact() {
        return if TypeDefinition::has_descriptor(type_) { kExactMatchLastSupertype } else { kExactMatchOnly };
    }
    kMayBeSubtype
}

pub unsafe fn GetDebugName(
    zone: *mut Zone,
    module: *const WasmModule,
    wire_bytes: *const WireBytesStorage,
    index: i32,
) -> basic_string_view<i8, char_traits_i8> {
    let mut module_bytes: __Cr_optional_15d95<ModuleWireBytes> =
        ((**(wire_bytes as *const *const WireBytesStorage_vtable)).GetModuleBytes)(wire_bytes);
    // V8_ENABLE_WASM_SIMD256_REVEC
    if __optional_storage_base_ModuleWireBytes::__Cr_has_value_const_8f61d(
        &raw const module_bytes.base.base.base.base.base,
    ) && ((*v8_flags.p()).trace_turbo.to_bool()
        || (*v8_flags.p()).trace_turbo_scheduled.to_bool()
        || (*v8_flags.p()).trace_turbo_graph.to_bool()
        || (*v8_flags.p()).print_wasm_code.to_bool()
        || (*v8_flags.p()).trace_wasm_revectorize.to_bool())
    {
        let name = LazilyGeneratedNames::LookupFunctionName(
            &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
            *__Cr_optional_15d95::<ModuleWireBytes>::__Cr_value_8f9cf(&raw mut module_bytes),
            index as u32,
        );
        if !name.is_empty() {
            let name_len = name.length() as i32;
            let index_name = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(zone, name_len as usize);
            rt::memcpy(
                index_name as *mut rt::c_void,
                (*__Cr_optional_15d95::<ModuleWireBytes>::__Cr_op_arrow_35013(&raw mut module_bytes))
                    .start()
                    .offset(name.offset() as isize) as *const rt::c_void,
                name_len as usize,
            );
            return basic_string_view::<i8, char_traits_i8>::new_T(index_name, name_len as usize);
        }
    }
    rt::local!(name_vector, __Cr_array_b7f31<i8, 24>);
    let name_len = SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<24>(name_vector),
        c"wasm-function#%d".as_ptr(),
        rt::va!(index),
    );
    let index_name = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(zone, name_len as usize);
    rt::memcpy(
        index_name as *mut rt::c_void,
        __Cr_array_b7f31::<i8, 24>::data(name_vector) as *const rt::c_void,
        name_len as usize,
    );
    basic_string_view::<i8, char_traits_i8>::new_T(index_name, name_len as usize)
}

pub unsafe fn GetTrapIdForTrap(reason: TrapReason) -> TrapId {
    match reason {
        kTrapUnreachable => {
            const { assert!(trap_id::kTrapUnreachable == builtin::ThrowWasmTrapUnreachable, "trap id mismatch") };
            trap_id::kTrapUnreachable
        }
        kTrapMemOutOfBounds => {
            const { assert!(trap_id::kTrapMemOutOfBounds == builtin::ThrowWasmTrapMemOutOfBounds, "trap id mismatch") };
            trap_id::kTrapMemOutOfBounds
        }
        kTrapUnalignedAccess => {
            const { assert!(trap_id::kTrapUnalignedAccess == builtin::ThrowWasmTrapUnalignedAccess, "trap id mismatch") };
            trap_id::kTrapUnalignedAccess
        }
        kTrapDivByZero => {
            const { assert!(trap_id::kTrapDivByZero == builtin::ThrowWasmTrapDivByZero, "trap id mismatch") };
            trap_id::kTrapDivByZero
        }
        kTrapDivUnrepresentable => {
            const {
                assert!(
                    trap_id::kTrapDivUnrepresentable == builtin::ThrowWasmTrapDivUnrepresentable,
                    "trap id mismatch"
                )
            };
            trap_id::kTrapDivUnrepresentable
        }
        kTrapRemByZero => {
            const { assert!(trap_id::kTrapRemByZero == builtin::ThrowWasmTrapRemByZero, "trap id mismatch") };
            trap_id::kTrapRemByZero
        }
        kTrapFloatUnrepresentable => {
            const {
                assert!(
                    trap_id::kTrapFloatUnrepresentable == builtin::ThrowWasmTrapFloatUnrepresentable,
                    "trap id mismatch"
                )
            };
            trap_id::kTrapFloatUnrepresentable
        }
        kTrapNullFunc => {
            const { assert!(trap_id::kTrapNullFunc == builtin::ThrowWasmTrapNullFunc, "trap id mismatch") };
            trap_id::kTrapNullFunc
        }
        kTrapFuncSigMismatch => {
            const { assert!(trap_id::kTrapFuncSigMismatch == builtin::ThrowWasmTrapFuncSigMismatch, "trap id mismatch") };
            trap_id::kTrapFuncSigMismatch
        }
        kTrapDataSegmentOutOfBounds => {
            const {
                assert!(
                    trap_id::kTrapDataSegmentOutOfBounds == builtin::ThrowWasmTrapDataSegmentOutOfBounds,
                    "trap id mismatch"
                )
            };
            trap_id::kTrapDataSegmentOutOfBounds
        }
        kTrapElementSegmentOutOfBounds => {
            const {
                assert!(
                    trap_id::kTrapElementSegmentOutOfBounds == builtin::ThrowWasmTrapElementSegmentOutOfBounds,
                    "trap id mismatch"
                )
            };
            trap_id::kTrapElementSegmentOutOfBounds
        }
        kTrapTableOutOfBounds => {
            const { assert!(trap_id::kTrapTableOutOfBounds == builtin::ThrowWasmTrapTableOutOfBounds, "trap id mismatch") };
            trap_id::kTrapTableOutOfBounds
        }
        kTrapRethrowNull => {
            const { assert!(trap_id::kTrapRethrowNull == builtin::ThrowWasmTrapRethrowNull, "trap id mismatch") };
            trap_id::kTrapRethrowNull
        }
        kTrapNullDereference => {
            const { assert!(trap_id::kTrapNullDereference == builtin::ThrowWasmTrapNullDereference, "trap id mismatch") };
            trap_id::kTrapNullDereference
        }
        kTrapIllegalCast => {
            const { assert!(trap_id::kTrapIllegalCast == builtin::ThrowWasmTrapIllegalCast, "trap id mismatch") };
            trap_id::kTrapIllegalCast
        }
        kTrapArrayOutOfBounds => {
            const { assert!(trap_id::kTrapArrayOutOfBounds == builtin::ThrowWasmTrapArrayOutOfBounds, "trap id mismatch") };
            trap_id::kTrapArrayOutOfBounds
        }
        kTrapArrayTooLarge => {
            const { assert!(trap_id::kTrapArrayTooLarge == builtin::ThrowWasmTrapArrayTooLarge, "trap id mismatch") };
            trap_id::kTrapArrayTooLarge
        }
        kTrapResume => {
            const { assert!(trap_id::kTrapResume == builtin::ThrowWasmTrapResume, "trap id mismatch") };
            trap_id::kTrapResume
        }
        kTrapSuspend => {
            const { assert!(trap_id::kTrapSuspend == builtin::ThrowWasmTrapSuspend, "trap id mismatch") };
            trap_id::kTrapSuspend
        }
        kTrapSwitch => {
            const { assert!(trap_id::kTrapSwitch == builtin::ThrowWasmTrapSwitch, "trap id mismatch") };
            trap_id::kTrapSwitch
        }
        kTrapStringOffsetOutOfBounds => {
            const {
                assert!(
                    trap_id::kTrapStringOffsetOutOfBounds == builtin::ThrowWasmTrapStringOffsetOutOfBounds,
                    "trap id mismatch"
                )
            };
            trap_id::kTrapStringOffsetOutOfBounds
        }
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn GetContinuationResumeDescriptor(zone: *mut Zone) -> *mut CallDescriptor {
    let target_type = MachineType::Pointer();
    let target_loc = LinkageLocation::ForAnyRegister(target_type);
    // TODO(thibaudm): Add support for arguments and return values.
    let mut locations = SignatureBuilder_8166::new(zone, 0, 2);
    // The WasmFXResume builtin just forwards its register arguments (the stack
    // pointer and the argument buffer) to the target stack, so expect them to be
    // in the same registers on stack entry:
    SignatureBuilder_8166::AddParam_LinkageLocation(
        &raw mut locations,
        LinkageLocation::ForRegister(
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::internal_GetRegisterParameter_i32_07fad(0)
                .base
                .code() as i32,
            MachineType::Pointer(),
        ),
    );
    SignatureBuilder_8166::AddParam_LinkageLocation(
        &raw mut locations,
        LinkageLocation::ForRegister(
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::internal_GetRegisterParameter_i32_07fad(1)
                .base
                .code() as i32,
            MachineType::Pointer(),
        ),
    );
    let kCalleeSaveRegisters = RegListBase::<Register>::new();
    let kCalleeSaveFPRegisters = RegListBase::<XMMRegister>::new();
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
    Zone::New_CallDescriptor(
        zone,
        CallDescriptor::kResumeWasmContinuation,
        kInvalidEntrypointTag,
        target_type,
        target_loc,
        SignatureBuilder_8166::Get(&raw const locations),
        0,
        <Flags<u8>>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
        kCalleeSaveRegisters,
        kCalleeSaveFPRegisters,
        <Flags<u32>>::base_new_T_a7beb(/* flags */ CallDescriptor::kNoFlags),
        c"wasm-resume".as_ptr(),
        RegListBase::<Register>::new(),
        0,
        0,
        kDontAdaptArgumentsSentinel,
    )
}

/// General code uses the above configuration data.
pub unsafe fn GetWasmCallDescriptor_CanonicalValueType(
    zone: *mut Zone,
    fsig: *const Signature<CanonicalValueType>,
    call_kind: WasmCallKind,
    need_frame_state: bool,
) -> *mut CallDescriptor {
    if call_kind == kWasmContinuation {
        return GetContinuationResumeDescriptor(zone);
    }
    // The extra here is to accommodate the instance object as first parameter
    // and, when specified, the additional callable.
    let extra_callable_param = call_kind == kWasmImportWrapper || call_kind == kWasmCapiFunction;
    let mut parameter_slots: i32 = 0;
    let mut return_slots: i32 = 0;
    let location_sig = BuildLocations_CanonicalValueType(
        zone,
        fsig,
        extra_callable_param,
        &raw mut parameter_slots,
        &raw mut return_slots,
    );
    let kCalleeSaveRegisters = RegListBase::<Register>::new();
    let kCalleeSaveFPRegisters = RegListBase::<XMMRegister>::new();
    // The target for wasm calls is always a code object.
    let target_type = MachineType::Pointer();
    let target_loc = LinkageLocation::ForAnyRegister(target_type);
    let mut descriptor_kind: CallDescriptor_Kind = 0;
    let mut signature_hash = kInvalidWasmSignatureHash;
    match call_kind {
        kWasmFunction => {
            descriptor_kind = CallDescriptor::kCallWasmFunction;
        }
        kWasmIndirectFunction => {
            descriptor_kind = CallDescriptor::kCallWasmFunctionIndirect;
            signature_hash = SignatureHasher::Hash_Signature_CanonicalValueType(fsig);
        }
        kWasmImportWrapper => {
            descriptor_kind = CallDescriptor::kCallWasmImportWrapper;
        }
        kWasmCapiFunction => {
            descriptor_kind = CallDescriptor::kCallWasmCapiFunction;
        }
        kWasmContinuation => {
            // Already handled.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    let flags = <Flags<u32>>::base_new_T_a7beb(if need_frame_state {
        CallDescriptor::kNeedsFrameState
    } else {
        CallDescriptor::kNoFlags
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
    Zone::New_CallDescriptor(
        zone,
        descriptor_kind,
        kWasmEntrypointTag,
        target_type,
        target_loc,
        location_sig,
        parameter_slots as usize,
        <Flags<u8>>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
        kCalleeSaveRegisters,
        kCalleeSaveFPRegisters,
        flags,
        c"wasm-call".as_ptr(),
        RegListBase::<Register>::new(),
        return_slots as usize,
        signature_hash,
        kDontAdaptArgumentsSentinel,
    )
}

pub unsafe fn GetWasmCallDescriptor_ValueType(
    zone: *mut Zone,
    fsig: *const Signature<ValueType>,
    call_kind: WasmCallKind,
    need_frame_state: bool,
) -> *mut CallDescriptor {
    if call_kind == kWasmContinuation {
        return GetContinuationResumeDescriptor(zone);
    }
    // The extra here is to accommodate the instance object as first parameter
    // and, when specified, the additional callable.
    let extra_callable_param = call_kind == kWasmImportWrapper || call_kind == kWasmCapiFunction;
    let mut parameter_slots: i32 = 0;
    let mut return_slots: i32 = 0;
    let location_sig =
        BuildLocations_ValueType(zone, fsig, extra_callable_param, &raw mut parameter_slots, &raw mut return_slots);
    let kCalleeSaveRegisters = RegListBase::<Register>::new();
    let kCalleeSaveFPRegisters = RegListBase::<XMMRegister>::new();
    // The target for wasm calls is always a code object.
    let target_type = MachineType::Pointer();
    let target_loc = LinkageLocation::ForAnyRegister(target_type);
    let mut descriptor_kind: CallDescriptor_Kind = 0;
    let mut signature_hash = kInvalidWasmSignatureHash;
    match call_kind {
        kWasmFunction => {
            descriptor_kind = CallDescriptor::kCallWasmFunction;
        }
        kWasmIndirectFunction => {
            descriptor_kind = CallDescriptor::kCallWasmFunctionIndirect;
            signature_hash = SignatureHasher::Hash_FunctionSig(fsig);
        }
        kWasmImportWrapper => {
            descriptor_kind = CallDescriptor::kCallWasmImportWrapper;
        }
        kWasmCapiFunction => {
            descriptor_kind = CallDescriptor::kCallWasmCapiFunction;
        }
        kWasmContinuation => {
            // Already handled.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    let flags = <Flags<u32>>::base_new_T_a7beb(if need_frame_state {
        CallDescriptor::kNeedsFrameState
    } else {
        CallDescriptor::kNoFlags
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
    Zone::New_CallDescriptor(
        zone,
        descriptor_kind,
        kWasmEntrypointTag,
        target_type,
        target_loc,
        location_sig,
        parameter_slots as usize,
        <Flags<u8>>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
        kCalleeSaveRegisters,
        kCalleeSaveFPRegisters,
        flags,
        c"wasm-call".as_ptr(),
        RegListBase::<Register>::new(),
        return_slots as usize,
        signature_hash,
        kDontAdaptArgumentsSentinel,
    )
}

pub unsafe fn op_shl(os: *mut ostream, null_check: CheckForNull) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        os,
        if null_check == kWithoutNullCheck { c"no null check".as_ptr() } else { c"null check".as_ptr() },
    )
}

pub type SubtypeCheckExactness = u8;
pub const kMayBeSubtype: SubtypeCheckExactness = 0;
pub const kExactMatchOnly: SubtypeCheckExactness = 1;
pub const kExactMatchLastSupertype: SubtypeCheckExactness = 2;

#[inline(always)]
pub unsafe fn op_shl_SubtypeCheckExactness_ref(os: *mut ostream, exactness: SubtypeCheckExactness) -> *mut ostream {
    match exactness {
        kMayBeSubtype => return op_shl_char_traits_i8_i8_ptr(os, c"kMayBeSubtype".as_ptr()),
        kExactMatchOnly => return op_shl_char_traits_i8_i8_ptr(os, c"kExactMatchOnly".as_ptr()),
        kExactMatchLastSupertype => return op_shl_char_traits_i8_i8_ptr(os, c"kExactMatchLastSupertype".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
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
pub unsafe fn op_eq(p1: WasmTypeCheckConfig, p2: WasmTypeCheckConfig) -> bool {
    p1.from.op_eq(p2.from) && (p1.to.op_eq(p2.to) && p1.exactness == p2.exactness)
}

#[inline(always)]
pub unsafe fn op_shl_WasmTypeCheckConfig_ref(os: *mut ostream, p: *const WasmTypeCheckConfig) -> *mut ostream {
    rt::temp!(t_1, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    ValueTypeBase::name(t_1.p(), &raw const (*p).from.base);
    op_shl_SubtypeCheckExactness_ref(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live()), c" -> ".as_ptr()),
                {
                    ValueTypeBase::name(t_2.p(), &raw const (*p).to.base);
                    t_2.live()
                },
            ),
            c" @".as_ptr(),
        ),
        (*p).exactness,
    )
}

#[inline(always)]
pub unsafe fn hash_value(p: *const WasmTypeCheckConfig) -> usize {
    hash_combine_u32_u32_SubtypeCheckExactness(
        (*p).from.base.raw_bit_field(),
        &(*p).to.base.raw_bit_field(),
        &raw const (*p).exactness,
    )
}

pub const kCharWidthBailoutSentinel: i32 = 3;

pub type NullCheckStrategy = i32;
pub mod null_check_strategy {
    pub const kExplicit: i32 = 0;
    pub const kTrapHandler: i32 = 1;
}

pub const kNeedsBoundsCheck: StrongAlias<EnforceBoundsCheckTag, bool> =
    StrongAlias::<EnforceBoundsCheckTag, bool> { value_: true, _of: std::marker::PhantomData };

pub const kCanOmitBoundsCheck: StrongAlias<EnforceBoundsCheckTag, bool> =
    StrongAlias::<EnforceBoundsCheckTag, bool> { value_: false, _of: std::marker::PhantomData };

pub type BoundsCheckResult = i32;
pub mod bounds_check_result {
    /// Dynamically checked (using 1-2 conditional branches).
    pub const kDynamicallyChecked: i32 = 0;
    /// OOB handled via the trap handler.
    pub const kTrapHandler: i32 = 1;
    /// Statically known to be in bounds.
    pub const kInBounds: i32 = 2;
}

/// Static knowledge about whether a wasm-gc operation, such as struct.get, needs
/// a null check.
pub type CheckForNull = bool;
pub const kWithoutNullCheck: CheckForNull = false;
pub const kWithNullCheck: CheckForNull = true;

pub type WasmCallKind = u32;
pub const kWasmFunction: WasmCallKind = 0;
pub const kWasmIndirectFunction: WasmCallKind = 1;
pub const kWasmImportWrapper: WasmCallKind = 2;
pub const kWasmCapiFunction: WasmCallKind = 3;
pub const kWasmContinuation: WasmCallKind = 4;

pub unsafe fn BuildLocations_MachineType(
    zone: *mut Zone,
    sig: *const Signature<MachineType>,
    extra_callable_param: bool,
    parameter_slots: *mut i32,
    return_slots: *mut i32,
) -> *mut Signature<LinkageLocation> {
    let extra_params: i32 = if extra_callable_param { 2 } else { 1 };
    let mut locations = SignatureBuilder_8166::new(
        zone,
        Signature::<MachineType>::return_count(sig),
        Signature::<MachineType>::parameter_count(sig).wrapping_add(extra_params as usize),
    );
    // untagged_parameter_slots
    // untagged_return_slots
    IterateSignatureImpl_32dc(
        sig,
        extra_callable_param,
        &raw mut locations,
        std::ptr::null_mut::<i32>(),
        parameter_slots,
        std::ptr::null_mut::<i32>(),
        return_slots,
    );
    SignatureBuilder_8166::Get(&raw const locations)
}

pub unsafe fn BuildLocations_CanonicalValueType(
    zone: *mut Zone,
    sig: *const Signature<CanonicalValueType>,
    extra_callable_param: bool,
    parameter_slots: *mut i32,
    return_slots: *mut i32,
) -> *mut Signature<LinkageLocation> {
    let extra_params: i32 = if extra_callable_param { 2 } else { 1 };
    let mut locations = SignatureBuilder_8166::new(
        zone,
        Signature::<CanonicalValueType>::return_count(sig),
        Signature::<CanonicalValueType>::parameter_count(sig).wrapping_add(extra_params as usize),
    );
    // untagged_parameter_slots
    // untagged_return_slots
    IterateSignatureImpl_029c(
        sig,
        extra_callable_param,
        &raw mut locations,
        std::ptr::null_mut::<i32>(),
        parameter_slots,
        std::ptr::null_mut::<i32>(),
        return_slots,
    );
    SignatureBuilder_8166::Get(&raw const locations)
}

pub unsafe fn BuildLocations_ValueType(
    zone: *mut Zone,
    sig: *const Signature<ValueType>,
    extra_callable_param: bool,
    parameter_slots: *mut i32,
    return_slots: *mut i32,
) -> *mut Signature<LinkageLocation> {
    let extra_params: i32 = if extra_callable_param { 2 } else { 1 };
    let mut locations = SignatureBuilder_8166::new(
        zone,
        Signature::<ValueType>::return_count(sig),
        Signature::<ValueType>::parameter_count(sig).wrapping_add(extra_params as usize),
    );
    // untagged_parameter_slots
    // untagged_return_slots
    IterateSignatureImpl_c043(
        sig,
        extra_callable_param,
        &raw mut locations,
        std::ptr::null_mut::<i32>(),
        parameter_slots,
        std::ptr::null_mut::<i32>(),
        return_slots,
    );
    SignatureBuilder_8166::Get(&raw const locations)
}
