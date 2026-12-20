// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/signature-hashing.h

use crate::src::base::bit_field::{
    BitField_u32_0_3_usize, BitField_u32_17_10_usize, BitField_u32_3_3_usize, BitField_u32_6_11_usize,
    base_kShift_185f4, base_kShift_1b599, base_kShift_26d4c, base_kShift_45334,
};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{
    IsAnyTagged, IsIntegral, MachineRepresentation, MachineType, machine_representation,
};
use crate::src::codegen::register::AddArgumentPaddingSlots;
use crate::src::codegen::signature::{Signature, SignatureBuilder_8166};
use crate::src::codegen::x64::register_x64::kJSFunctionRegister;
use crate::src::deoptimizer::deoptimizer::Deoptimizer_GetWasmStackSlotsCounts_DummyResultCollector;
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_GetLiftoffFrameSize_DummyResultCollector;
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType, ValueType, ValueTypeBase};
use crate::src::wasm::wasm_limits::{kV8MaxWasmFunctionParams, kV8MaxWasmFunctionReturns};
use crate::src::wasm::wasm_linkage::{
    LinkageLocationAllocator, kFpParamRegisters, kFpReturnRegisters, kGpParamRegisters, kGpReturnRegisters,
    kSimd128ParamRegisters, kSimd128ReturnRegisters,
};

#[inline]
pub unsafe fn GetMachineRepresentation_ValueTypeBase(type_: ValueTypeBase) -> MachineRepresentation {
    type_.machine_representation()
}

#[inline]
pub unsafe fn GetMachineRepresentation(type_: MachineType) -> MachineRepresentation { type_.representation() }

/// This shared helper ensures that {GetWasmCallDescriptor} and
/// {SignatureHasher::Hash} remain in sync.
/// The {SigType} type must match the {Signature} class, i.e. must support:
///    size_t parameter_count();
///    size_t return_count();
///    T GetParam(size_t index);   for T in {ValueType, MachineType}
///    T GetReturn(size_t index);  for T in {ValueType, MachineType}
/// The {ResultCollector} type must match the {LocationSignature::Builder}
/// class, i.e. must support:
///    void AddParamAt(size_t index, LinkageLocation location);
///    void AddReturnAt(size_t index, LinkageLocation location);
/// {extra_callable_param} configures adding the implicit "callable" parameter
/// that import call wrappers have, hard-coded to use the kJSFunctionRegister.
pub unsafe fn wasm_IterateSignatureImpl_DummyResultCollector_FunctionSig_FunctionSig_ptr_bool_DummyResultCollector_ref_i_0383d(
    sig: *const Signature<ValueType>,
    extra_callable_param: bool,
    locations: *mut TurboshaftGraphBuildingInterface_GetLiftoffFrameSize_DummyResultCollector,
    untagged_parameter_slots: *mut i32,
    total_parameter_slots: *mut i32,
    untagged_return_slots: *mut i32,
    total_return_slots: *mut i32,
) {
    let kParamsSlotOffset: i32 = 0;
    let mut params = LinkageLocationAllocator::new::<6, 6>(
        kGpParamRegisters.p(),
        kFpParamRegisters.p(),
        *kSimd128ParamRegisters.p(),
        kParamsSlotOffset,
    );
    // The instance object.
    TurboshaftGraphBuildingInterface_GetLiftoffFrameSize_DummyResultCollector::AddParamAt(
        locations,
        0,
        LinkageLocationAllocator::Next(&raw mut params, machine_representation::kTaggedPointer),
    );
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = Signature::<ValueType>::parameter_count(sig);
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetParam(sig, i).base);
        // Skip tagged parameters (e.g. any-ref).
        if IsAnyTagged(param) {
            has_tagged_param = true;
            continue;
        }
        TurboshaftGraphBuildingInterface_GetLiftoffFrameSize_DummyResultCollector::AddParamAt(
            locations,
            i.wrapping_add(param_offset),
            LinkageLocationAllocator::Next(&raw mut params, param),
        );
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut params); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots = LinkageLocationAllocator::NumStackSlots(&raw const params);
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetParam(sig, i).base);
            if !IsAnyTagged(param) {
                // Skip untagged parameters.
                continue;
            }
            TurboshaftGraphBuildingInterface_GetLiftoffFrameSize_DummyResultCollector::AddParamAt(
                locations,
                i.wrapping_add(param_offset),
                LinkageLocationAllocator::Next(&raw mut params, param),
            );
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        TurboshaftGraphBuildingInterface_GetLiftoffFrameSize_DummyResultCollector::AddParamAt(
            locations,
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::ForRegister(kJSFunctionRegister.base.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = AddArgumentPaddingSlots(LinkageLocationAllocator::NumStackSlots(&raw const params));
    if !total_parameter_slots.is_null() {
        *total_parameter_slots = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let mut rets = LinkageLocationAllocator::new::<2, 2>(
        kGpReturnRegisters.p(),
        kFpReturnRegisters.p(),
        *kSimd128ReturnRegisters.p(),
        params_stack_height,
    );
    let return_count = Signature::<ValueType>::return_count(sig);
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetReturn(sig, i).base);
        if IsAnyTagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        TurboshaftGraphBuildingInterface_GetLiftoffFrameSize_DummyResultCollector::AddReturnAt(
            locations,
            i,
            LinkageLocationAllocator::Next(&raw mut rets, ret_),
        );
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut rets); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetReturn(sig, i).base);
            if !IsAnyTagged(ret_) {
                continue;
            }
            TurboshaftGraphBuildingInterface_GetLiftoffFrameSize_DummyResultCollector::AddReturnAt(
                locations,
                i,
                LinkageLocationAllocator::Next(&raw mut rets, ret_),
            );
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
}

pub unsafe fn wasm_IterateSignatureImpl_DummyResultCollector_FunctionSig_FunctionSig_ptr_bool_DummyResultCollector_ref_i_81db9(
    sig: *const Signature<ValueType>,
    extra_callable_param: bool,
    locations: *mut Deoptimizer_GetWasmStackSlotsCounts_DummyResultCollector,
    untagged_parameter_slots: *mut i32,
    total_parameter_slots: *mut i32,
    untagged_return_slots: *mut i32,
    total_return_slots: *mut i32,
) {
    let kParamsSlotOffset: i32 = 0;
    let mut params = LinkageLocationAllocator::new::<6, 6>(
        kGpParamRegisters.p(),
        kFpParamRegisters.p(),
        *kSimd128ParamRegisters.p(),
        kParamsSlotOffset,
    );
    // The instance object.
    Deoptimizer_GetWasmStackSlotsCounts_DummyResultCollector::AddParamAt(
        locations,
        0,
        LinkageLocationAllocator::Next(&raw mut params, machine_representation::kTaggedPointer),
    );
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = Signature::<ValueType>::parameter_count(sig);
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetParam(sig, i).base);
        // Skip tagged parameters (e.g. any-ref).
        if IsAnyTagged(param) {
            has_tagged_param = true;
            continue;
        }
        Deoptimizer_GetWasmStackSlotsCounts_DummyResultCollector::AddParamAt(
            locations,
            i.wrapping_add(param_offset),
            LinkageLocationAllocator::Next(&raw mut params, param),
        );
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut params); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots = LinkageLocationAllocator::NumStackSlots(&raw const params);
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetParam(sig, i).base);
            if !IsAnyTagged(param) {
                // Skip untagged parameters.
                continue;
            }
            Deoptimizer_GetWasmStackSlotsCounts_DummyResultCollector::AddParamAt(
                locations,
                i.wrapping_add(param_offset),
                LinkageLocationAllocator::Next(&raw mut params, param),
            );
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        Deoptimizer_GetWasmStackSlotsCounts_DummyResultCollector::AddParamAt(
            locations,
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::ForRegister(kJSFunctionRegister.base.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = AddArgumentPaddingSlots(LinkageLocationAllocator::NumStackSlots(&raw const params));
    if !total_parameter_slots.is_null() {
        *total_parameter_slots = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let mut rets = LinkageLocationAllocator::new::<2, 2>(
        kGpReturnRegisters.p(),
        kFpReturnRegisters.p(),
        *kSimd128ReturnRegisters.p(),
        params_stack_height,
    );
    let return_count = Signature::<ValueType>::return_count(sig);
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetReturn(sig, i).base);
        if IsAnyTagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        Deoptimizer_GetWasmStackSlotsCounts_DummyResultCollector::AddReturnAt(
            locations,
            i,
            LinkageLocationAllocator::Next(&raw mut rets, ret_),
        );
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut rets); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetReturn(sig, i).base);
            if !IsAnyTagged(ret_) {
                continue;
            }
            Deoptimizer_GetWasmStackSlotsCounts_DummyResultCollector::AddReturnAt(
                locations,
                i,
                LinkageLocationAllocator::Next(&raw mut rets, ret_),
            );
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
}

pub unsafe fn IterateSignatureImpl_32dc(
    sig: *const Signature<MachineType>,
    extra_callable_param: bool,
    locations: *mut SignatureBuilder_8166,
    untagged_parameter_slots: *mut i32,
    total_parameter_slots: *mut i32,
    untagged_return_slots: *mut i32,
    total_return_slots: *mut i32,
) {
    let kParamsSlotOffset: i32 = 0;
    let mut params = LinkageLocationAllocator::new::<6, 6>(
        kGpParamRegisters.p(),
        kFpParamRegisters.p(),
        *kSimd128ParamRegisters.p(),
        kParamsSlotOffset,
    );
    // The instance object.
    SignatureBuilder_8166::AddParamAt(
        locations,
        0,
        LinkageLocationAllocator::Next(&raw mut params, machine_representation::kTaggedPointer),
    );
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = Signature::<MachineType>::parameter_count(sig);
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = GetMachineRepresentation(Signature::<MachineType>::GetParam(sig, i));
        // Skip tagged parameters (e.g. any-ref).
        if IsAnyTagged(param) {
            has_tagged_param = true;
            continue;
        }
        SignatureBuilder_8166::AddParamAt(
            locations,
            i.wrapping_add(param_offset),
            LinkageLocationAllocator::Next(&raw mut params, param),
        );
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut params); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots = LinkageLocationAllocator::NumStackSlots(&raw const params);
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = GetMachineRepresentation(Signature::<MachineType>::GetParam(sig, i));
            if !IsAnyTagged(param) {
                // Skip untagged parameters.
                continue;
            }
            SignatureBuilder_8166::AddParamAt(
                locations,
                i.wrapping_add(param_offset),
                LinkageLocationAllocator::Next(&raw mut params, param),
            );
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        SignatureBuilder_8166::AddParamAt(
            locations,
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::ForRegister(kJSFunctionRegister.base.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = AddArgumentPaddingSlots(LinkageLocationAllocator::NumStackSlots(&raw const params));
    if !total_parameter_slots.is_null() {
        *total_parameter_slots = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let mut rets = LinkageLocationAllocator::new::<2, 2>(
        kGpReturnRegisters.p(),
        kFpReturnRegisters.p(),
        *kSimd128ReturnRegisters.p(),
        params_stack_height,
    );
    let return_count = Signature::<MachineType>::return_count(sig);
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = GetMachineRepresentation(Signature::<MachineType>::GetReturn(sig, i));
        if IsAnyTagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        SignatureBuilder_8166::AddReturnAt(locations, i, LinkageLocationAllocator::Next(&raw mut rets, ret_));
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut rets); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = GetMachineRepresentation(Signature::<MachineType>::GetReturn(sig, i));
            if !IsAnyTagged(ret_) {
                continue;
            }
            SignatureBuilder_8166::AddReturnAt(locations, i, LinkageLocationAllocator::Next(&raw mut rets, ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
}

pub unsafe fn IterateSignatureImpl_029c(
    sig: *const Signature<CanonicalValueType>,
    extra_callable_param: bool,
    locations: *mut SignatureBuilder_8166,
    untagged_parameter_slots: *mut i32,
    total_parameter_slots: *mut i32,
    untagged_return_slots: *mut i32,
    total_return_slots: *mut i32,
) {
    let kParamsSlotOffset: i32 = 0;
    let mut params = LinkageLocationAllocator::new::<6, 6>(
        kGpParamRegisters.p(),
        kFpParamRegisters.p(),
        *kSimd128ParamRegisters.p(),
        kParamsSlotOffset,
    );
    // The instance object.
    SignatureBuilder_8166::AddParamAt(
        locations,
        0,
        LinkageLocationAllocator::Next(&raw mut params, machine_representation::kTaggedPointer),
    );
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = Signature::<CanonicalValueType>::parameter_count(sig);
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = GetMachineRepresentation_ValueTypeBase(Signature::<CanonicalValueType>::GetParam(sig, i).base);
        // Skip tagged parameters (e.g. any-ref).
        if IsAnyTagged(param) {
            has_tagged_param = true;
            continue;
        }
        SignatureBuilder_8166::AddParamAt(
            locations,
            i.wrapping_add(param_offset),
            LinkageLocationAllocator::Next(&raw mut params, param),
        );
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut params); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots = LinkageLocationAllocator::NumStackSlots(&raw const params);
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = GetMachineRepresentation_ValueTypeBase(Signature::<CanonicalValueType>::GetParam(sig, i).base);
            if !IsAnyTagged(param) {
                // Skip untagged parameters.
                continue;
            }
            SignatureBuilder_8166::AddParamAt(
                locations,
                i.wrapping_add(param_offset),
                LinkageLocationAllocator::Next(&raw mut params, param),
            );
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        SignatureBuilder_8166::AddParamAt(
            locations,
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::ForRegister(kJSFunctionRegister.base.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = AddArgumentPaddingSlots(LinkageLocationAllocator::NumStackSlots(&raw const params));
    if !total_parameter_slots.is_null() {
        *total_parameter_slots = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let mut rets = LinkageLocationAllocator::new::<2, 2>(
        kGpReturnRegisters.p(),
        kFpReturnRegisters.p(),
        *kSimd128ReturnRegisters.p(),
        params_stack_height,
    );
    let return_count = Signature::<CanonicalValueType>::return_count(sig);
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = GetMachineRepresentation_ValueTypeBase(Signature::<CanonicalValueType>::GetReturn(sig, i).base);
        if IsAnyTagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        SignatureBuilder_8166::AddReturnAt(locations, i, LinkageLocationAllocator::Next(&raw mut rets, ret_));
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut rets); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = GetMachineRepresentation_ValueTypeBase(Signature::<CanonicalValueType>::GetReturn(sig, i).base);
            if !IsAnyTagged(ret_) {
                continue;
            }
            SignatureBuilder_8166::AddReturnAt(locations, i, LinkageLocationAllocator::Next(&raw mut rets, ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
}

pub unsafe fn IterateSignatureImpl_c043(
    sig: *const Signature<ValueType>,
    extra_callable_param: bool,
    locations: *mut SignatureBuilder_8166,
    untagged_parameter_slots: *mut i32,
    total_parameter_slots: *mut i32,
    untagged_return_slots: *mut i32,
    total_return_slots: *mut i32,
) {
    let kParamsSlotOffset: i32 = 0;
    let mut params = LinkageLocationAllocator::new::<6, 6>(
        kGpParamRegisters.p(),
        kFpParamRegisters.p(),
        *kSimd128ParamRegisters.p(),
        kParamsSlotOffset,
    );
    // The instance object.
    SignatureBuilder_8166::AddParamAt(
        locations,
        0,
        LinkageLocationAllocator::Next(&raw mut params, machine_representation::kTaggedPointer),
    );
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = Signature::<ValueType>::parameter_count(sig);
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetParam(sig, i).base);
        // Skip tagged parameters (e.g. any-ref).
        if IsAnyTagged(param) {
            has_tagged_param = true;
            continue;
        }
        SignatureBuilder_8166::AddParamAt(
            locations,
            i.wrapping_add(param_offset),
            LinkageLocationAllocator::Next(&raw mut params, param),
        );
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut params); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots = LinkageLocationAllocator::NumStackSlots(&raw const params);
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetParam(sig, i).base);
            if !IsAnyTagged(param) {
                // Skip untagged parameters.
                continue;
            }
            SignatureBuilder_8166::AddParamAt(
                locations,
                i.wrapping_add(param_offset),
                LinkageLocationAllocator::Next(&raw mut params, param),
            );
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        SignatureBuilder_8166::AddParamAt(
            locations,
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::ForRegister(kJSFunctionRegister.base.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = AddArgumentPaddingSlots(LinkageLocationAllocator::NumStackSlots(&raw const params));
    if !total_parameter_slots.is_null() {
        *total_parameter_slots = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let mut rets = LinkageLocationAllocator::new::<2, 2>(
        kGpReturnRegisters.p(),
        kFpReturnRegisters.p(),
        *kSimd128ReturnRegisters.p(),
        params_stack_height,
    );
    let return_count = Signature::<ValueType>::return_count(sig);
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetReturn(sig, i).base);
        if IsAnyTagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        SignatureBuilder_8166::AddReturnAt(locations, i, LinkageLocationAllocator::Next(&raw mut rets, ret_));
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut rets); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetReturn(sig, i).base);
            if !IsAnyTagged(ret_) {
                continue;
            }
            SignatureBuilder_8166::AddReturnAt(locations, i, LinkageLocationAllocator::Next(&raw mut rets, ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
}

pub unsafe fn IterateSignatureImpl_SignatureHasher_49ee(
    sig: *const Signature<CanonicalValueType>,
    extra_callable_param: bool,
    locations: *mut SignatureHasher,
    untagged_parameter_slots: *mut i32,
    total_parameter_slots: *mut i32,
    untagged_return_slots: *mut i32,
    total_return_slots: *mut i32,
) {
    let kParamsSlotOffset: i32 = 0;
    let mut params = LinkageLocationAllocator::new::<6, 6>(
        kGpParamRegisters.p(),
        kFpParamRegisters.p(),
        *kSimd128ParamRegisters.p(),
        kParamsSlotOffset,
    );
    // The instance object.
    SignatureHasher::AddParamAt(
        locations,
        0,
        LinkageLocationAllocator::Next(&raw mut params, machine_representation::kTaggedPointer),
    );
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = Signature::<CanonicalValueType>::parameter_count(sig);
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = GetMachineRepresentation_ValueTypeBase(Signature::<CanonicalValueType>::GetParam(sig, i).base);
        // Skip tagged parameters (e.g. any-ref).
        if IsAnyTagged(param) {
            has_tagged_param = true;
            continue;
        }
        SignatureHasher::AddParamAt(
            locations,
            i.wrapping_add(param_offset),
            LinkageLocationAllocator::Next(&raw mut params, param),
        );
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut params); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots = LinkageLocationAllocator::NumStackSlots(&raw const params);
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = GetMachineRepresentation_ValueTypeBase(Signature::<CanonicalValueType>::GetParam(sig, i).base);
            if !IsAnyTagged(param) {
                // Skip untagged parameters.
                continue;
            }
            SignatureHasher::AddParamAt(
                locations,
                i.wrapping_add(param_offset),
                LinkageLocationAllocator::Next(&raw mut params, param),
            );
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        SignatureHasher::AddParamAt(
            locations,
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::ForRegister(kJSFunctionRegister.base.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = AddArgumentPaddingSlots(LinkageLocationAllocator::NumStackSlots(&raw const params));
    if !total_parameter_slots.is_null() {
        *total_parameter_slots = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let mut rets = LinkageLocationAllocator::new::<2, 2>(
        kGpReturnRegisters.p(),
        kFpReturnRegisters.p(),
        *kSimd128ReturnRegisters.p(),
        params_stack_height,
    );
    let return_count = Signature::<CanonicalValueType>::return_count(sig);
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = GetMachineRepresentation_ValueTypeBase(Signature::<CanonicalValueType>::GetReturn(sig, i).base);
        if IsAnyTagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        SignatureHasher::AddReturnAt(locations, i, LinkageLocationAllocator::Next(&raw mut rets, ret_));
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut rets); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = GetMachineRepresentation_ValueTypeBase(Signature::<CanonicalValueType>::GetReturn(sig, i).base);
            if !IsAnyTagged(ret_) {
                continue;
            }
            SignatureHasher::AddReturnAt(locations, i, LinkageLocationAllocator::Next(&raw mut rets, ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
}

pub unsafe fn IterateSignatureImpl_SignatureHasher_FunctionSig(
    sig: *const Signature<ValueType>,
    extra_callable_param: bool,
    locations: *mut SignatureHasher,
    untagged_parameter_slots: *mut i32,
    total_parameter_slots: *mut i32,
    untagged_return_slots: *mut i32,
    total_return_slots: *mut i32,
) {
    let kParamsSlotOffset: i32 = 0;
    let mut params = LinkageLocationAllocator::new::<6, 6>(
        kGpParamRegisters.p(),
        kFpParamRegisters.p(),
        *kSimd128ParamRegisters.p(),
        kParamsSlotOffset,
    );
    // The instance object.
    SignatureHasher::AddParamAt(
        locations,
        0,
        LinkageLocationAllocator::Next(&raw mut params, machine_representation::kTaggedPointer),
    );
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = Signature::<ValueType>::parameter_count(sig);
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetParam(sig, i).base);
        // Skip tagged parameters (e.g. any-ref).
        if IsAnyTagged(param) {
            has_tagged_param = true;
            continue;
        }
        SignatureHasher::AddParamAt(
            locations,
            i.wrapping_add(param_offset),
            LinkageLocationAllocator::Next(&raw mut params, param),
        );
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut params); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots = LinkageLocationAllocator::NumStackSlots(&raw const params);
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetParam(sig, i).base);
            if !IsAnyTagged(param) {
                // Skip untagged parameters.
                continue;
            }
            SignatureHasher::AddParamAt(
                locations,
                i.wrapping_add(param_offset),
                LinkageLocationAllocator::Next(&raw mut params, param),
            );
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        SignatureHasher::AddParamAt(
            locations,
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::ForRegister(kJSFunctionRegister.base.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = AddArgumentPaddingSlots(LinkageLocationAllocator::NumStackSlots(&raw const params));
    if !total_parameter_slots.is_null() {
        *total_parameter_slots = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let mut rets = LinkageLocationAllocator::new::<2, 2>(
        kGpReturnRegisters.p(),
        kFpReturnRegisters.p(),
        *kSimd128ReturnRegisters.p(),
        params_stack_height,
    );
    let return_count = Signature::<ValueType>::return_count(sig);
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetReturn(sig, i).base);
        if IsAnyTagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        SignatureHasher::AddReturnAt(locations, i, LinkageLocationAllocator::Next(&raw mut rets, ret_));
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut rets); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = GetMachineRepresentation_ValueTypeBase(Signature::<ValueType>::GetReturn(sig, i).base);
            if !IsAnyTagged(ret_) {
                continue;
            }
            SignatureHasher::AddReturnAt(locations, i, LinkageLocationAllocator::Next(&raw mut rets, ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
}

pub unsafe fn IterateSignatureImpl_SignatureHasher_CanonicalSig(
    sig: *const CanonicalSig,
    extra_callable_param: bool,
    locations: *mut SignatureHasher,
    untagged_parameter_slots: *mut i32,
    total_parameter_slots: *mut i32,
    untagged_return_slots: *mut i32,
    total_return_slots: *mut i32,
) {
    let kParamsSlotOffset: i32 = 0;
    let mut params = LinkageLocationAllocator::new::<6, 6>(
        kGpParamRegisters.p(),
        kFpParamRegisters.p(),
        *kSimd128ParamRegisters.p(),
        kParamsSlotOffset,
    );
    // The instance object.
    SignatureHasher::AddParamAt(
        locations,
        0,
        LinkageLocationAllocator::Next(&raw mut params, machine_representation::kTaggedPointer),
    );
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>);
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = GetMachineRepresentation_ValueTypeBase(
            Signature::<CanonicalValueType>::GetParam(sig as *const Signature<CanonicalValueType>, i).base,
        );
        // Skip tagged parameters (e.g. any-ref).
        if IsAnyTagged(param) {
            has_tagged_param = true;
            continue;
        }
        SignatureHasher::AddParamAt(
            locations,
            i.wrapping_add(param_offset),
            LinkageLocationAllocator::Next(&raw mut params, param),
        );
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut params); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots = LinkageLocationAllocator::NumStackSlots(&raw const params);
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = GetMachineRepresentation_ValueTypeBase(
                Signature::<CanonicalValueType>::GetParam(sig as *const Signature<CanonicalValueType>, i).base,
            );
            if !IsAnyTagged(param) {
                // Skip untagged parameters.
                continue;
            }
            SignatureHasher::AddParamAt(
                locations,
                i.wrapping_add(param_offset),
                LinkageLocationAllocator::Next(&raw mut params, param),
            );
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        SignatureHasher::AddParamAt(
            locations,
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::ForRegister(kJSFunctionRegister.base.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = AddArgumentPaddingSlots(LinkageLocationAllocator::NumStackSlots(&raw const params));
    if !total_parameter_slots.is_null() {
        *total_parameter_slots = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let mut rets = LinkageLocationAllocator::new::<2, 2>(
        kGpReturnRegisters.p(),
        kFpReturnRegisters.p(),
        *kSimd128ReturnRegisters.p(),
        params_stack_height,
    );
    let return_count = Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>);
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = GetMachineRepresentation_ValueTypeBase(
            Signature::<CanonicalValueType>::GetReturn(sig as *const Signature<CanonicalValueType>, i).base,
        );
        if IsAnyTagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        SignatureHasher::AddReturnAt(locations, i, LinkageLocationAllocator::Next(&raw mut rets, ret_));
    }
    LinkageLocationAllocator::EndSlotArea(&raw mut rets); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = GetMachineRepresentation_ValueTypeBase(
                Signature::<CanonicalValueType>::GetReturn(sig as *const Signature<CanonicalValueType>, i).base,
            );
            if !IsAnyTagged(ret_) {
                continue;
            }
            SignatureHasher::AddReturnAt(locations, i, LinkageLocationAllocator::Next(&raw mut rets, ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots = LinkageLocationAllocator::NumStackSlots(&raw const rets);
    }
}

/// Computes a "signature hash" for sandbox hardening: two functions should have
/// the same "signature hash" iff mixing them up (due to in-sandbox corruption)
/// cannot possibly lead to a sandbox escape. That means in particular that we
/// must ensure the following properties:
/// - there must be no tagged/untagged mixups among parameters passed in GP
///   registers.
/// - there must be no tagged/untagged mixups among parameters passed on the
///   stack.
/// - there must be no mismatch in the sizes of the stack regions used for
///   passing parameters.
/// - these same properties must hold for return values.
/// To achieve this, we simulate the linkage locations that
/// {GetWasmCallDescriptor} would assign, and collect the counts of
/// tagged/untagged parameters in registers and on the stack, respectively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureHasher {
    pub params_: SignatureHasher_Counts,
    pub rets_: SignatureHasher_Counts,
}
// Make sure we can return the full result (params + results) in a uint64_t.
const _: () = assert!(SignatureHasher::kTotalWidth * 2 <= 64);
// Also, we use ~uint64_t{0} as an invalid signature marker, so make sure that
// this can't be a valid signature.
const _: () = assert!(SignatureHasher::kTotalWidth * 2 < 64);
// Make sure we chose the bit fields large enough.
const _: () = assert!(rt::len(kGpParamRegisters.p()) <= BitField_u32_0_3_usize::base_kNumValues_6749e);
const _: () = assert!(rt::len(kGpParamRegisters.p()) <= BitField_u32_3_3_usize::base_kNumValues_4c86d);
const _: () = assert!(rt::len(kGpReturnRegisters.p()) <= BitField_u32_0_3_usize::base_kNumValues_6749e);
const _: () = assert!(rt::len(kGpReturnRegisters.p()) <= BitField_u32_3_3_usize::base_kNumValues_4c86d);
const _: () = assert!(kV8MaxWasmFunctionParams <= BitField_u32_17_10_usize::base_kNumValues_45698);
const _: () = assert!(kV8MaxWasmFunctionReturns <= BitField_u32_17_10_usize::base_kNumValues_45698);

impl SignatureHasher {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            params_: SignatureHasher_Counts {
                tagged_in_reg_: 0,
                untagged_in_reg_: 0,
                tagged_on_stack_: 0,
                untagged_on_stack_: 0,
            },
            rets_: SignatureHasher_Counts {
                tagged_in_reg_: 0,
                untagged_in_reg_: 0,
                tagged_on_stack_: 0,
                untagged_on_stack_: 0,
            },
        }
    }

    #[inline]
    pub unsafe fn Hash_Signature_CanonicalValueType(sig: *const Signature<CanonicalValueType>) -> usize {
        let mut hasher = Self::new();
        // It seems tempting to use the {total_*_slots} return values here
        // to compute {hasher.*.tagged_on_stack_}, but that would be
        // incorrect in the presence of padding slots (on arm64).
        // no extra callable parameter
        // total_parameter_slots
        // total_return_slots
        IterateSignatureImpl_SignatureHasher_49ee(
            sig,
            false,
            &raw mut hasher,
            &raw mut hasher.params_.untagged_on_stack_,
            std::ptr::null_mut::<i32>(),
            &raw mut hasher.rets_.untagged_on_stack_,
            std::ptr::null_mut::<i32>(),
        );
        Self::GetHash(&raw const hasher)
    }

    #[inline]
    pub unsafe fn Hash_FunctionSig(sig: *const Signature<ValueType>) -> usize {
        let mut hasher = Self::new();
        // It seems tempting to use the {total_*_slots} return values here
        // to compute {hasher.*.tagged_on_stack_}, but that would be
        // incorrect in the presence of padding slots (on arm64).
        // no extra callable parameter
        // total_parameter_slots
        // total_return_slots
        IterateSignatureImpl_SignatureHasher_FunctionSig(
            sig,
            false,
            &raw mut hasher,
            &raw mut hasher.params_.untagged_on_stack_,
            std::ptr::null_mut::<i32>(),
            &raw mut hasher.rets_.untagged_on_stack_,
            std::ptr::null_mut::<i32>(),
        );
        Self::GetHash(&raw const hasher)
    }

    #[inline]
    pub unsafe fn Hash_CanonicalSig(sig: *const CanonicalSig) -> usize {
        let mut hasher = Self::new();
        // It seems tempting to use the {total_*_slots} return values here
        // to compute {hasher.*.tagged_on_stack_}, but that would be
        // incorrect in the presence of padding slots (on arm64).
        // no extra callable parameter
        // total_parameter_slots
        // total_return_slots
        IterateSignatureImpl_SignatureHasher_CanonicalSig(
            sig,
            false,
            &raw mut hasher,
            &raw mut hasher.params_.untagged_on_stack_,
            std::ptr::null_mut::<i32>(),
            &raw mut hasher.rets_.untagged_on_stack_,
            std::ptr::null_mut::<i32>(),
        );
        Self::GetHash(&raw const hasher)
    }

    #[inline]
    pub unsafe fn AddParamAt(this: *mut Self, index: usize, location: LinkageLocation) {
        if index == 0 {
            // Skip the instance object.
            return;
        }
        Self::CountLocation(this, location, &raw mut (*this).params_);
    }

    #[inline]
    pub unsafe fn AddReturnAt(this: *mut Self, index: usize, location: LinkageLocation) {
        Self::CountLocation(this, location, &raw mut (*this).rets_);
    }

    pub const kTotalWidth: i32 = BitField_u32_17_10_usize::kLastUsedBit + 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureHasher_Counts {
    pub tagged_in_reg_: i32,
    pub untagged_in_reg_: i32,
    pub tagged_on_stack_: i32,
    pub untagged_on_stack_: i32,
}

impl SignatureHasher_Counts {
    #[inline]
    pub unsafe fn GetHash(self) -> usize {
        BitField_u32_0_3_usize::base_encode_u32_3f161::<
            { BitField_u32_0_3_usize::base_kMax_1ba10 },
            { base_kShift_185f4 },
        >(self.untagged_in_reg_ as u32)
            | BitField_u32_3_3_usize::base_encode_u32_3f161::<
                { BitField_u32_3_3_usize::base_kMax_b3d1b },
                { base_kShift_26d4c },
            >(self.tagged_in_reg_ as u32)
            | BitField_u32_6_11_usize::base_encode_u32_3f161::<
                { BitField_u32_6_11_usize::base_kMax_b9dea },
                { base_kShift_1b599 },
            >(self.untagged_on_stack_ as u32)
            | BitField_u32_17_10_usize::base_encode_u32_3f161::<
                { BitField_u32_17_10_usize::base_kMax_5e528 },
                { base_kShift_45334 },
            >(self.tagged_on_stack_ as u32)
    }
}

impl SignatureHasher {
    #[inline]
    pub unsafe fn GetHash(this: *const Self) -> usize {
        (*this).rets_.GetHash().wrapping_shl(Self::kTotalWidth as u32) | (*this).params_.GetHash()
    }

    #[inline]
    pub unsafe fn CountLocation(this: *mut Self, loc: LinkageLocation, counts: *mut SignatureHasher_Counts) {
        let type_ = loc.GetType();
        if !loc.IsRegister() {
            // Tagged values always occupy exactly one stack slot, so counting
            // values is equivalent to counting slots here. {untagged_on_stack_}
            // is still taken from {IterateSignatureImpl} because untagged values
            // (e.g. S128) can occupy multiple slots.
            if type_.IsTagged() {
                (*counts).tagged_on_stack_ = (*counts).tagged_on_stack_.wrapping_add(1);
            }
            return;
        }
        if type_.IsTagged() {
            (*counts).tagged_in_reg_ = (*counts).tagged_in_reg_.wrapping_add(1);
        } else if IsIntegral(type_.representation()) {
            (*counts).untagged_in_reg_ = (*counts).untagged_in_reg_.wrapping_add(1);
        } else {
            // No need to count FP registers.
        }
    }
}
