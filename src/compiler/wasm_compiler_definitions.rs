// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-compiler-definitions.cc, src/compiler/wasm-compiler-definitions.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::span::span_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::EnforceBoundsCheck;
use crate::src::codegen::interface_descriptors::StaticCallInterfaceDescriptor_WasmFXResumeDescriptor;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::reglist_base::{RegListBase_Register, RegListBase_XMMRegister};
use crate::src::codegen::signature::{
    FunctionSig, LocationSignature, MachineSignature, SignatureBuilder_8166, Signature_CanonicalValueType,
};
use crate::src::common::globals::kInvalidWasmSignatureHash;
use crate::src::compiler::common_operator::{TrapId, trap_id};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptor_Kind};
use crate::src::compiler::operator::Operator;
use crate::src::copies::base::flags::base_Flags_Flag_u32_e813d;
use crate::src::copies::base::hashing::hash_combine_u32_u32_SubtypeCheckExactness;
use crate::src::copies::lib::__optional::optional::{__optional_storage_base_ModuleWireBytes, optional_ModuleWireBytes};
use crate::src::copies::lib::array::array_i8_24;
use crate::src::flags::flags::v8_flags;
use crate::src::sandbox::code_entrypoint_tag::{kInvalidEntrypointTag, kWasmEntrypointTag};
use crate::src::wasm::compilation_environment::{WireBytesStorage, WireBytesStorage_vtable};
use crate::src::wasm::signature_hashing::{
    IterateSignatureImpl_029c, IterateSignatureImpl_32dc, IterateSignatureImpl_c043, SignatureHasher,
};
use crate::src::wasm::value_type::{HeapType, ValueType, ValueTypeBase};
use crate::src::wasm::wasm_module::{LazilyGeneratedNames, TypeDefinition, WasmModule};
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
    let type_: *const TypeDefinition = WasmModule::type_(module, target.ref_index());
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
) -> string_view {
    let mut module_bytes: optional_ModuleWireBytes =
        ((**(wire_bytes as *const *const WireBytesStorage_vtable)).GetModuleBytes)(wire_bytes);
    if __optional_storage_base_ModuleWireBytes::has_value(&raw const module_bytes.base.base.base.base.base)
        && ((*v8_flags.p()).trace_turbo.to_bool()
            || (*v8_flags.p()).trace_turbo_scheduled.to_bool()
            || (*v8_flags.p()).trace_turbo_graph.to_bool()
            || (*v8_flags.p()).print_wasm_code.to_bool()
            || (*v8_flags.p()).trace_wasm_revectorize.to_bool())
    {
        let name = LazilyGeneratedNames::LookupFunctionName(
            &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
            *optional_ModuleWireBytes::value(&raw mut module_bytes),
            index as u32,
        );
        if !name.is_empty() {
            let name_len = name.length() as i32;
            let index_name = Zone::AllocateArray_i8_i8_array(zone, name_len as usize);
            rt::memcpy(
                index_name as *mut rt::c_void,
                (*optional_ModuleWireBytes::op_arrow(&raw mut module_bytes)).start().offset(name.offset() as isize)
                    as *const rt::c_void,
                name_len as usize,
            );
            return string_view::new_i8_ptr_usize(index_name, name_len as usize);
        }
    }
    rt::large!(name_vector, array_i8_24);
    let name_len = SNPrintF(span_i8::new_i8_24(name_vector), c"wasm-function#%d".as_ptr(), rt::va!(index));
    let index_name = Zone::AllocateArray_i8_i8_array(zone, name_len as usize);
    rt::memcpy(index_name as *mut rt::c_void, array_i8_24::data(name_vector) as *const rt::c_void, name_len as usize);
    string_view::new_i8_ptr_usize(index_name, name_len as usize)
}

pub unsafe fn GetTrapIdForTrap(reason: TrapReason) -> TrapId {
    match reason {
        kTrapUnreachable => trap_id::kTrapUnreachable,
        kTrapMemOutOfBounds => trap_id::kTrapMemOutOfBounds,
        kTrapUnalignedAccess => trap_id::kTrapUnalignedAccess,
        kTrapDivByZero => trap_id::kTrapDivByZero,
        kTrapDivUnrepresentable => trap_id::kTrapDivUnrepresentable,
        kTrapRemByZero => trap_id::kTrapRemByZero,
        kTrapFloatUnrepresentable => trap_id::kTrapFloatUnrepresentable,
        kTrapNullFunc => trap_id::kTrapNullFunc,
        kTrapFuncSigMismatch => trap_id::kTrapFuncSigMismatch,
        kTrapDataSegmentOutOfBounds => trap_id::kTrapDataSegmentOutOfBounds,
        kTrapElementSegmentOutOfBounds => trap_id::kTrapElementSegmentOutOfBounds,
        kTrapTableOutOfBounds => trap_id::kTrapTableOutOfBounds,
        kTrapRethrowNull => trap_id::kTrapRethrowNull,
        kTrapNullDereference => trap_id::kTrapNullDereference,
        kTrapIllegalCast => trap_id::kTrapIllegalCast,
        kTrapArrayOutOfBounds => trap_id::kTrapArrayOutOfBounds,
        kTrapArrayTooLarge => trap_id::kTrapArrayTooLarge,
        kTrapResume => trap_id::kTrapResume,
        kTrapSuspend => trap_id::kTrapSuspend,
        kTrapSwitch => trap_id::kTrapSwitch,
        kTrapStringOffsetOutOfBounds => trap_id::kTrapStringOffsetOutOfBounds,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn GetContinuationResumeDescriptor(zone: *mut Zone) -> *mut CallDescriptor {
    let mut target_type = MachineType::Pointer();
    let mut target_loc = LinkageLocation::ForAnyRegister(target_type);
    // TODO(thibaudm): Add support for arguments and return values.
    let mut locations = SignatureBuilder_8166::new_Zone(zone, 0, 2);
    // The WasmFXResume builtin just forwards its register arguments (the stack
    // pointer and the argument buffer) to the target stack, so expect them to be
    // in the same registers on stack entry:
    SignatureBuilder_8166::AddParam(
        &raw mut locations,
        LinkageLocation::ForRegister(
            StaticCallInterfaceDescriptor_WasmFXResumeDescriptor::GetRegisterParameter(0).base.code() as i32,
            MachineType::Pointer(),
        ),
    );
    SignatureBuilder_8166::AddParam(
        &raw mut locations,
        LinkageLocation::ForRegister(
            StaticCallInterfaceDescriptor_WasmFXResumeDescriptor::GetRegisterParameter(1).base.code() as i32,
            MachineType::Pointer(),
        ),
    );
    let kCalleeSaveRegisters = RegListBase_Register::new();
    let kCalleeSaveFPRegisters = RegListBase_XMMRegister::new();
    Zone::New_CallDescriptor_acea(
        zone,
        &mut CallDescriptor::kResumeWasmContinuation,
        &mut kInvalidEntrypointTag,
        &raw mut target_type,
        &raw mut target_loc,
        &mut SignatureBuilder_8166::Get(&raw const locations),
        &mut 0,
        &mut Operator::kNoProperties,
        &raw const kCalleeSaveRegisters,
        &raw const kCalleeSaveFPRegisters,
        &mut CallDescriptor::kNoFlags,
        c"wasm-resume".as_ptr() as *const [i8; 12],
        &mut RegListBase_Register::new(),
        &mut 0,
        &mut 0,
    )
}

// General code uses the above configuration data.
pub unsafe fn GetWasmCallDescriptor_CanonicalValueType(
    zone: *mut Zone,
    fsig: *const Signature_CanonicalValueType,
    call_kind: WasmCallKind,
    need_frame_state: bool,
) -> *mut CallDescriptor {
    if call_kind as i32 == kWasmContinuation as i32 {
        return GetContinuationResumeDescriptor(zone);
    }
    // The extra here is to accommodate the instance object as first parameter
    // and, when specified, the additional callable.
    let extra_callable_param: bool =
        call_kind as i32 == kWasmImportWrapper as i32 || call_kind as i32 == kWasmCapiFunction as i32;
    let mut parameter_slots: i32 = 0;
    let mut return_slots: i32 = 0;
    let mut location_sig = BuildLocations_CanonicalValueType(
        zone,
        fsig,
        extra_callable_param,
        &raw mut parameter_slots,
        &raw mut return_slots,
    );
    let kCalleeSaveRegisters = RegListBase_Register::new();
    let kCalleeSaveFPRegisters = RegListBase_XMMRegister::new();
    // The target for wasm calls is always a code object.
    let mut target_type = MachineType::Pointer();
    let mut target_loc = LinkageLocation::ForAnyRegister(target_type);
    let mut descriptor_kind: CallDescriptor_Kind = 0;
    let mut signature_hash: usize = kInvalidWasmSignatureHash;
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
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    let mut flags = base_Flags_Flag_u32_e813d::new_Flag(if need_frame_state {
        CallDescriptor::kNeedsFrameState
    } else {
        CallDescriptor::kNoFlags
    });
    Zone::New_CallDescriptor_b0bc(
        zone,
        &raw mut descriptor_kind,
        &mut kWasmEntrypointTag,
        &raw mut target_type,
        &raw mut target_loc,
        &raw mut location_sig,
        &raw mut parameter_slots,
        &mut Operator::kNoProperties,
        &raw const kCalleeSaveRegisters,
        &raw const kCalleeSaveFPRegisters,
        &raw mut flags,
        c"wasm-call".as_ptr() as *const [i8; 10],
        &mut RegListBase_Register::new(),
        &raw mut return_slots,
        &raw mut signature_hash,
    )
}

pub unsafe fn GetWasmCallDescriptor_ValueType(
    zone: *mut Zone,
    fsig: *const FunctionSig,
    call_kind: WasmCallKind,
    need_frame_state: bool,
) -> *mut CallDescriptor {
    if call_kind as i32 == kWasmContinuation as i32 {
        return GetContinuationResumeDescriptor(zone);
    }
    // The extra here is to accommodate the instance object as first parameter
    // and, when specified, the additional callable.
    let extra_callable_param: bool =
        call_kind as i32 == kWasmImportWrapper as i32 || call_kind as i32 == kWasmCapiFunction as i32;
    let mut parameter_slots: i32 = 0;
    let mut return_slots: i32 = 0;
    let mut location_sig =
        BuildLocations_ValueType(zone, fsig, extra_callable_param, &raw mut parameter_slots, &raw mut return_slots);
    let kCalleeSaveRegisters = RegListBase_Register::new();
    let kCalleeSaveFPRegisters = RegListBase_XMMRegister::new();
    // The target for wasm calls is always a code object.
    let mut target_type = MachineType::Pointer();
    let mut target_loc = LinkageLocation::ForAnyRegister(target_type);
    let mut descriptor_kind: CallDescriptor_Kind = 0;
    let mut signature_hash: usize = kInvalidWasmSignatureHash;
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
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    let mut flags = base_Flags_Flag_u32_e813d::new_Flag(if need_frame_state {
        CallDescriptor::kNeedsFrameState
    } else {
        CallDescriptor::kNoFlags
    });
    Zone::New_CallDescriptor_b0bc(
        zone,
        &raw mut descriptor_kind,
        &mut kWasmEntrypointTag,
        &raw mut target_type,
        &raw mut target_loc,
        &raw mut location_sig,
        &raw mut parameter_slots,
        &mut Operator::kNoProperties,
        &raw const kCalleeSaveRegisters,
        &raw const kCalleeSaveFPRegisters,
        &raw mut flags,
        c"wasm-call".as_ptr() as *const [i8; 10],
        &mut RegListBase_Register::new(),
        &raw mut return_slots,
        &raw mut signature_hash,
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

// If {to} is nullable, it means that null passes the check.
// {from} may change in compiler optimization passes as the object's type gets
// narrowed.
// TODO(12166): Add modules if we have cross-module inlining.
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
    rt::temp!(t_1, string);
    rt::temp!(t_2, string);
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

pub const kNeedsBoundsCheck: EnforceBoundsCheck = EnforceBoundsCheck { value_: true };

pub const kCanOmitBoundsCheck: EnforceBoundsCheck = EnforceBoundsCheck { value_: false };

pub type BoundsCheckResult = i32;
pub mod bounds_check_result {
    pub const kDynamicallyChecked: i32 = 0;
    pub const kTrapHandler: i32 = 1;
    pub const kInBounds: i32 = 2;
}

// Static knowledge about whether a wasm-gc operation, such as struct.get, needs
// a null check.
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
    sig: *const MachineSignature,
    extra_callable_param: bool,
    parameter_slots: *mut i32,
    return_slots: *mut i32,
) -> *mut LocationSignature {
    let extra_params: i32 = if extra_callable_param { 2 } else { 1 };
    let mut locations = SignatureBuilder_8166::new_Zone(
        zone,
        MachineSignature::return_count(sig),
        MachineSignature::parameter_count(sig).wrapping_add(extra_params as usize),
    );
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
    sig: *const Signature_CanonicalValueType,
    extra_callable_param: bool,
    parameter_slots: *mut i32,
    return_slots: *mut i32,
) -> *mut LocationSignature {
    let extra_params: i32 = if extra_callable_param { 2 } else { 1 };
    let mut locations = SignatureBuilder_8166::new_Zone(
        zone,
        Signature_CanonicalValueType::return_count(sig),
        Signature_CanonicalValueType::parameter_count(sig).wrapping_add(extra_params as usize),
    );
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
    sig: *const FunctionSig,
    extra_callable_param: bool,
    parameter_slots: *mut i32,
    return_slots: *mut i32,
) -> *mut LocationSignature {
    let extra_params: i32 = if extra_callable_param { 2 } else { 1 };
    let mut locations = SignatureBuilder_8166::new_Zone(
        zone,
        FunctionSig::return_count(sig),
        FunctionSig::parameter_count(sig).wrapping_add(extra_params as usize),
    );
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
