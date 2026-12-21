// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/signature-hashing.h

use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_17, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_6, BitField};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, is_any_tagged, is_integral};
use crate::src::codegen::register::add_argument_padding_slots;
use crate::src::codegen::signature::{FunctionSig, LocationSignature, MachineSignature, Signature, SignatureBuilder};
use crate::src::codegen::x64::register_x64::JS_FUNCTION_REGISTER;
use crate::src::compiler::wasm_compiler_definitions;
use crate::src::deoptimizer::deoptimizer::GetWasmStackSlotsCountsDummyResultCollector;
use crate::src::wasm::turboshaft_graph_interface::GetLiftoffFrameSizeDummyResultCollector;
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType, ValueTypeBase};
use crate::src::wasm::wasm_limits::{V8_MAX_WASM_FUNCTION_PARAMS, V8_MAX_WASM_FUNCTION_RETURNS};
use crate::src::wasm::wasm_linkage::{
    FP_PARAM_REGISTERS, FP_RETURN_REGISTERS, GP_PARAM_REGISTERS, GP_RETURN_REGISTERS, LinkageLocationAllocator,
    SIMD128_PARAM_REGISTERS, SIMD128_RETURN_REGISTERS,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::codegen::machine_type::is_floating_point};

#[inline]
pub unsafe fn get_machine_representation(type_: ValueTypeBase) -> MachineRepresentation {
    type_.machine_representation()
}

#[inline]
pub unsafe fn get_machine_representation_machine_type(type_: MachineType) -> MachineRepresentation {
    type_.representation()
}

/// This shared helper ensures that {get_wasm_call_descriptor} and
/// {SignatureHasher::Hash} remain in sync.
/// The {SigType} type must match the {Signature} class, i.e. must support:
///    size_t parameter_count();
///    size_t return_count();
///    T GetParam(size_t index);   for T in {ValueType, MachineType}
///    T get_return(size_t index);  for T in {ValueType, MachineType}
/// The {ResultCollector} type must match the {LocationSignature::Builder}
/// class, i.e. must support:
///    void add_param_at(size_t index, LinkageLocation location);
///    void add_return_at(size_t index, LinkageLocation location);
/// {extra_callable_param} configures adding the implicit "callable" parameter
/// that import call wrappers have, hard-coded to use the JS_FUNCTION_REGISTER.
pub unsafe fn iterate_signature_impl_function_sig_dummy_result_collector(
    sig: Ptr<FunctionSig>,
    extra_callable_param: bool,
    locations: Ptr<GetWasmStackSlotsCountsDummyResultCollector>,
    untagged_parameter_slots: Ptr<i32>,
    total_parameter_slots: Ptr<i32>,
    untagged_return_slots: Ptr<i32>,
    total_return_slots: Ptr<i32>,
) {
    let params_slot_offset: i32 = 0;
    let params = LinkageLocationAllocator::new::<6, 6>(
        GP_PARAM_REGISTERS.p(),
        FP_PARAM_REGISTERS.p(),
        *SIMD128_PARAM_REGISTERS.p(),
        params_slot_offset,
    );
    // The instance object.
    locations.add_param_at(0, params.next(MachineRepresentation::TaggedPointer));
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = sig.parameter_count();
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = get_machine_representation(sig.get_param(i).base);
        // Skip tagged parameters (e.g. any-ref).
        if is_any_tagged(param) {
            has_tagged_param = true;
            continue;
        }
        locations.add_param_at(i + param_offset, params.next(param));
    }
    params.end_slot_area(); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots.m() = params.num_stack_slots();
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = get_machine_representation(sig.get_param(i).base);
            if !is_any_tagged(param) {
                // Skip untagged parameters.
                continue;
            }
            locations.add_param_at(i + param_offset, params.next(param));
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        locations.add_param_at(
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::for_register(JS_FUNCTION_REGISTER.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = add_argument_padding_slots(params.num_stack_slots());
    if !total_parameter_slots.is_null() {
        *total_parameter_slots.m() = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let rets = LinkageLocationAllocator::new::<2, 2>(
        GP_RETURN_REGISTERS.p(),
        FP_RETURN_REGISTERS.p(),
        *SIMD128_RETURN_REGISTERS.p(),
        params_stack_height,
    );
    let return_count = sig.return_count();
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = get_machine_representation(sig.get_return(i).base);
        if is_any_tagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        locations.add_return_at(i, rets.next(ret_));
    }
    rets.end_slot_area(); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots.m() = rets.num_stack_slots();
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = get_machine_representation(sig.get_return(i).base);
            if !is_any_tagged(ret_) {
                continue;
            }
            locations.add_return_at(i, rets.next(ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots.m() = rets.num_stack_slots();
    }
}

pub unsafe fn iterate_signature_impl_function_sig_dummy_result_collector_2(
    sig: Ptr<FunctionSig>,
    extra_callable_param: bool,
    locations: Ptr<GetLiftoffFrameSizeDummyResultCollector>,
    untagged_parameter_slots: Ptr<i32>,
    total_parameter_slots: Ptr<i32>,
    untagged_return_slots: Ptr<i32>,
    total_return_slots: Ptr<i32>,
) {
    let params_slot_offset: i32 = 0;
    let params = LinkageLocationAllocator::new::<6, 6>(
        GP_PARAM_REGISTERS.p(),
        FP_PARAM_REGISTERS.p(),
        *SIMD128_PARAM_REGISTERS.p(),
        params_slot_offset,
    );
    // The instance object.
    locations.add_param_at(0, params.next(MachineRepresentation::TaggedPointer));
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = sig.parameter_count();
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = get_machine_representation(sig.get_param(i).base);
        // Skip tagged parameters (e.g. any-ref).
        if is_any_tagged(param) {
            has_tagged_param = true;
            continue;
        }
        locations.add_param_at(i + param_offset, params.next(param));
    }
    params.end_slot_area(); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots.m() = params.num_stack_slots();
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = get_machine_representation(sig.get_param(i).base);
            if !is_any_tagged(param) {
                // Skip untagged parameters.
                continue;
            }
            locations.add_param_at(i + param_offset, params.next(param));
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        locations.add_param_at(
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::for_register(JS_FUNCTION_REGISTER.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = add_argument_padding_slots(params.num_stack_slots());
    if !total_parameter_slots.is_null() {
        *total_parameter_slots.m() = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let rets = LinkageLocationAllocator::new::<2, 2>(
        GP_RETURN_REGISTERS.p(),
        FP_RETURN_REGISTERS.p(),
        *SIMD128_RETURN_REGISTERS.p(),
        params_stack_height,
    );
    let return_count = sig.return_count();
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = get_machine_representation(sig.get_return(i).base);
        if is_any_tagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        locations.add_return_at(i, rets.next(ret_));
    }
    rets.end_slot_area(); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots.m() = rets.num_stack_slots();
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = get_machine_representation(sig.get_return(i).base);
            if !is_any_tagged(ret_) {
                continue;
            }
            locations.add_return_at(i, rets.next(ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots.m() = rets.num_stack_slots();
    }
}

pub unsafe fn iterate_signature_impl_machine_signature(
    sig: Ptr<MachineSignature>,
    extra_callable_param: bool,
    locations: Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>,
    untagged_parameter_slots: Ptr<i32>,
    total_parameter_slots: Ptr<i32>,
    untagged_return_slots: Ptr<i32>,
    total_return_slots: Ptr<i32>,
) {
    let params_slot_offset: i32 = 0;
    let params = LinkageLocationAllocator::new::<6, 6>(
        GP_PARAM_REGISTERS.p(),
        FP_PARAM_REGISTERS.p(),
        *SIMD128_PARAM_REGISTERS.p(),
        params_slot_offset,
    );
    // The instance object.
    locations.add_param_at(0, params.next(MachineRepresentation::TaggedPointer));
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = sig.parameter_count();
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = get_machine_representation_machine_type(sig.get_param(i));
        // Skip tagged parameters (e.g. any-ref).
        if is_any_tagged(param) {
            has_tagged_param = true;
            continue;
        }
        locations.add_param_at(i + param_offset, params.next(param));
    }
    params.end_slot_area(); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots.m() = params.num_stack_slots();
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = get_machine_representation_machine_type(sig.get_param(i));
            if !is_any_tagged(param) {
                // Skip untagged parameters.
                continue;
            }
            locations.add_param_at(i + param_offset, params.next(param));
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        locations.add_param_at(
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::for_register(JS_FUNCTION_REGISTER.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = add_argument_padding_slots(params.num_stack_slots());
    if !total_parameter_slots.is_null() {
        *total_parameter_slots.m() = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let rets = LinkageLocationAllocator::new::<2, 2>(
        GP_RETURN_REGISTERS.p(),
        FP_RETURN_REGISTERS.p(),
        *SIMD128_RETURN_REGISTERS.p(),
        params_stack_height,
    );
    let return_count = sig.return_count();
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = get_machine_representation_machine_type(sig.get_return(i));
        if is_any_tagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        locations.add_return_at(i, rets.next(ret_));
    }
    rets.end_slot_area(); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots.m() = rets.num_stack_slots();
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = get_machine_representation_machine_type(sig.get_return(i));
            if !is_any_tagged(ret_) {
                continue;
            }
            locations.add_return_at(i, rets.next(ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots.m() = rets.num_stack_slots();
    }
}

pub unsafe fn iterate_signature_impl_canonical_value_type_location_signature(
    sig: Ptr<Signature<CanonicalValueType>>,
    extra_callable_param: bool,
    locations: Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>,
    untagged_parameter_slots: Ptr<i32>,
    total_parameter_slots: Ptr<i32>,
    untagged_return_slots: Ptr<i32>,
    total_return_slots: Ptr<i32>,
) {
    let params_slot_offset: i32 = 0;
    let params = LinkageLocationAllocator::new::<6, 6>(
        GP_PARAM_REGISTERS.p(),
        FP_PARAM_REGISTERS.p(),
        *SIMD128_PARAM_REGISTERS.p(),
        params_slot_offset,
    );
    // The instance object.
    locations.add_param_at(0, params.next(MachineRepresentation::TaggedPointer));
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = sig.parameter_count();
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = get_machine_representation(sig.get_param(i).base);
        // Skip tagged parameters (e.g. any-ref).
        if is_any_tagged(param) {
            has_tagged_param = true;
            continue;
        }
        locations.add_param_at(i + param_offset, params.next(param));
    }
    params.end_slot_area(); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots.m() = params.num_stack_slots();
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = get_machine_representation(sig.get_param(i).base);
            if !is_any_tagged(param) {
                // Skip untagged parameters.
                continue;
            }
            locations.add_param_at(i + param_offset, params.next(param));
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        locations.add_param_at(
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::for_register(JS_FUNCTION_REGISTER.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = add_argument_padding_slots(params.num_stack_slots());
    if !total_parameter_slots.is_null() {
        *total_parameter_slots.m() = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let rets = LinkageLocationAllocator::new::<2, 2>(
        GP_RETURN_REGISTERS.p(),
        FP_RETURN_REGISTERS.p(),
        *SIMD128_RETURN_REGISTERS.p(),
        params_stack_height,
    );
    let return_count = sig.return_count();
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = get_machine_representation(sig.get_return(i).base);
        if is_any_tagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        locations.add_return_at(i, rets.next(ret_));
    }
    rets.end_slot_area(); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots.m() = rets.num_stack_slots();
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = get_machine_representation(sig.get_return(i).base);
            if !is_any_tagged(ret_) {
                continue;
            }
            locations.add_return_at(i, rets.next(ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots.m() = rets.num_stack_slots();
    }
}

pub unsafe fn iterate_signature_impl_function_sig_location_signature(
    sig: Ptr<FunctionSig>,
    extra_callable_param: bool,
    locations: Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>,
    untagged_parameter_slots: Ptr<i32>,
    total_parameter_slots: Ptr<i32>,
    untagged_return_slots: Ptr<i32>,
    total_return_slots: Ptr<i32>,
) {
    let params_slot_offset: i32 = 0;
    let params = LinkageLocationAllocator::new::<6, 6>(
        GP_PARAM_REGISTERS.p(),
        FP_PARAM_REGISTERS.p(),
        *SIMD128_PARAM_REGISTERS.p(),
        params_slot_offset,
    );
    // The instance object.
    locations.add_param_at(0, params.next(MachineRepresentation::TaggedPointer));
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = sig.parameter_count();
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = get_machine_representation(sig.get_param(i).base);
        // Skip tagged parameters (e.g. any-ref).
        if is_any_tagged(param) {
            has_tagged_param = true;
            continue;
        }
        locations.add_param_at(i + param_offset, params.next(param));
    }
    params.end_slot_area(); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots.m() = params.num_stack_slots();
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = get_machine_representation(sig.get_param(i).base);
            if !is_any_tagged(param) {
                // Skip untagged parameters.
                continue;
            }
            locations.add_param_at(i + param_offset, params.next(param));
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        locations.add_param_at(
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::for_register(JS_FUNCTION_REGISTER.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = add_argument_padding_slots(params.num_stack_slots());
    if !total_parameter_slots.is_null() {
        *total_parameter_slots.m() = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let rets = LinkageLocationAllocator::new::<2, 2>(
        GP_RETURN_REGISTERS.p(),
        FP_RETURN_REGISTERS.p(),
        *SIMD128_RETURN_REGISTERS.p(),
        params_stack_height,
    );
    let return_count = sig.return_count();
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = get_machine_representation(sig.get_return(i).base);
        if is_any_tagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        locations.add_return_at(i, rets.next(ret_));
    }
    rets.end_slot_area(); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots.m() = rets.num_stack_slots();
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = get_machine_representation(sig.get_return(i).base);
            if !is_any_tagged(ret_) {
                continue;
            }
            locations.add_return_at(i, rets.next(ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots.m() = rets.num_stack_slots();
    }
}

pub unsafe fn iterate_signature_impl_canonical_value_type_signature_hasher(
    sig: Ptr<Signature<CanonicalValueType>>,
    extra_callable_param: bool,
    locations: Ptr<SignatureHasher>,
    untagged_parameter_slots: Ptr<i32>,
    total_parameter_slots: Ptr<i32>,
    untagged_return_slots: Ptr<i32>,
    total_return_slots: Ptr<i32>,
) {
    let params_slot_offset: i32 = 0;
    let params = LinkageLocationAllocator::new::<6, 6>(
        GP_PARAM_REGISTERS.p(),
        FP_PARAM_REGISTERS.p(),
        *SIMD128_PARAM_REGISTERS.p(),
        params_slot_offset,
    );
    // The instance object.
    locations.add_param_at(0, params.next(MachineRepresentation::TaggedPointer));
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = sig.parameter_count();
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = get_machine_representation(sig.get_param(i).base);
        // Skip tagged parameters (e.g. any-ref).
        if is_any_tagged(param) {
            has_tagged_param = true;
            continue;
        }
        locations.add_param_at(i + param_offset, params.next(param));
    }
    params.end_slot_area(); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots.m() = params.num_stack_slots();
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = get_machine_representation(sig.get_param(i).base);
            if !is_any_tagged(param) {
                // Skip untagged parameters.
                continue;
            }
            locations.add_param_at(i + param_offset, params.next(param));
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        locations.add_param_at(
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::for_register(JS_FUNCTION_REGISTER.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = add_argument_padding_slots(params.num_stack_slots());
    if !total_parameter_slots.is_null() {
        *total_parameter_slots.m() = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let rets = LinkageLocationAllocator::new::<2, 2>(
        GP_RETURN_REGISTERS.p(),
        FP_RETURN_REGISTERS.p(),
        *SIMD128_RETURN_REGISTERS.p(),
        params_stack_height,
    );
    let return_count = sig.return_count();
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = get_machine_representation(sig.get_return(i).base);
        if is_any_tagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        locations.add_return_at(i, rets.next(ret_));
    }
    rets.end_slot_area(); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots.m() = rets.num_stack_slots();
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = get_machine_representation(sig.get_return(i).base);
            if !is_any_tagged(ret_) {
                continue;
            }
            locations.add_return_at(i, rets.next(ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots.m() = rets.num_stack_slots();
    }
}

pub unsafe fn iterate_signature_impl_function_sig_signature_hasher(
    sig: Ptr<FunctionSig>,
    extra_callable_param: bool,
    locations: Ptr<SignatureHasher>,
    untagged_parameter_slots: Ptr<i32>,
    total_parameter_slots: Ptr<i32>,
    untagged_return_slots: Ptr<i32>,
    total_return_slots: Ptr<i32>,
) {
    let params_slot_offset: i32 = 0;
    let params = LinkageLocationAllocator::new::<6, 6>(
        GP_PARAM_REGISTERS.p(),
        FP_PARAM_REGISTERS.p(),
        *SIMD128_PARAM_REGISTERS.p(),
        params_slot_offset,
    );
    // The instance object.
    locations.add_param_at(0, params.next(MachineRepresentation::TaggedPointer));
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = sig.parameter_count();
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = get_machine_representation(sig.get_param(i).base);
        // Skip tagged parameters (e.g. any-ref).
        if is_any_tagged(param) {
            has_tagged_param = true;
            continue;
        }
        locations.add_param_at(i + param_offset, params.next(param));
    }
    params.end_slot_area(); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots.m() = params.num_stack_slots();
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = get_machine_representation(sig.get_param(i).base);
            if !is_any_tagged(param) {
                // Skip untagged parameters.
                continue;
            }
            locations.add_param_at(i + param_offset, params.next(param));
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        locations.add_param_at(
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::for_register(JS_FUNCTION_REGISTER.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = add_argument_padding_slots(params.num_stack_slots());
    if !total_parameter_slots.is_null() {
        *total_parameter_slots.m() = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let rets = LinkageLocationAllocator::new::<2, 2>(
        GP_RETURN_REGISTERS.p(),
        FP_RETURN_REGISTERS.p(),
        *SIMD128_RETURN_REGISTERS.p(),
        params_stack_height,
    );
    let return_count = sig.return_count();
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = get_machine_representation(sig.get_return(i).base);
        if is_any_tagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        locations.add_return_at(i, rets.next(ret_));
    }
    rets.end_slot_area(); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots.m() = rets.num_stack_slots();
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = get_machine_representation(sig.get_return(i).base);
            if !is_any_tagged(ret_) {
                continue;
            }
            locations.add_return_at(i, rets.next(ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots.m() = rets.num_stack_slots();
    }
}

pub unsafe fn iterate_signature_impl_canonical_sig(
    sig: Ptr<CanonicalSig>,
    extra_callable_param: bool,
    locations: Ptr<SignatureHasher>,
    untagged_parameter_slots: Ptr<i32>,
    total_parameter_slots: Ptr<i32>,
    untagged_return_slots: Ptr<i32>,
    total_return_slots: Ptr<i32>,
) {
    let params_slot_offset: i32 = 0;
    let params = LinkageLocationAllocator::new::<6, 6>(
        GP_PARAM_REGISTERS.p(),
        FP_PARAM_REGISTERS.p(),
        *SIMD128_PARAM_REGISTERS.p(),
        params_slot_offset,
    );
    // The instance object.
    locations.add_param_at(0, params.next(MachineRepresentation::TaggedPointer));
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = sig.parameter_count();
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = get_machine_representation(sig.get_param(i).base);
        // Skip tagged parameters (e.g. any-ref).
        if is_any_tagged(param) {
            has_tagged_param = true;
            continue;
        }
        locations.add_param_at(i + param_offset, params.next(param));
    }
    params.end_slot_area(); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots.m() = params.num_stack_slots();
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = get_machine_representation(sig.get_param(i).base);
            if !is_any_tagged(param) {
                // Skip untagged parameters.
                continue;
            }
            locations.add_param_at(i + param_offset, params.next(param));
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        locations.add_param_at(
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::for_register(JS_FUNCTION_REGISTER.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = add_argument_padding_slots(params.num_stack_slots());
    if !total_parameter_slots.is_null() {
        *total_parameter_slots.m() = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let rets = LinkageLocationAllocator::new::<2, 2>(
        GP_RETURN_REGISTERS.p(),
        FP_RETURN_REGISTERS.p(),
        *SIMD128_RETURN_REGISTERS.p(),
        params_stack_height,
    );
    let return_count = sig.return_count();
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = get_machine_representation(sig.get_return(i).base);
        if is_any_tagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        locations.add_return_at(i, rets.next(ret_));
    }
    rets.end_slot_area(); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots.m() = rets.num_stack_slots();
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = get_machine_representation(sig.get_return(i).base);
            if !is_any_tagged(ret_) {
                continue;
            }
            locations.add_return_at(i, rets.next(ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots.m() = rets.num_stack_slots();
    }
}

rt::forward!(Ptr<MachineSignature> as wasm_compiler_definitions::IterateSignatureImpl: iterate_signature_impl(sig: Self, extra_callable_param: bool, locations: Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>, untagged_parameter_slots: Ptr<i32>, total_parameter_slots: Ptr<i32>, untagged_return_slots: Ptr<i32>, total_return_slots: Ptr<i32>) = iterate_signature_impl_machine_signature);
rt::forward!(Ptr<Signature<CanonicalValueType>> as wasm_compiler_definitions::IterateSignatureImpl: iterate_signature_impl(sig: Self, extra_callable_param: bool, locations: Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>, untagged_parameter_slots: Ptr<i32>, total_parameter_slots: Ptr<i32>, untagged_return_slots: Ptr<i32>, total_return_slots: Ptr<i32>) = iterate_signature_impl_canonical_value_type_location_signature);
rt::forward!(Ptr<FunctionSig> as wasm_compiler_definitions::IterateSignatureImpl: iterate_signature_impl(sig: Self, extra_callable_param: bool, locations: Ptr<SignatureBuilder<LocationSignature, LinkageLocation>>, untagged_parameter_slots: Ptr<i32>, total_parameter_slots: Ptr<i32>, untagged_return_slots: Ptr<i32>, total_return_slots: Ptr<i32>) = iterate_signature_impl_function_sig_location_signature);
rt::forward!(Ptr<Signature<CanonicalValueType>> as IterateSignatureImpl: iterate_signature_impl(sig: Self, extra_callable_param: bool, locations: Ptr<SignatureHasher>, untagged_parameter_slots: Ptr<i32>, total_parameter_slots: Ptr<i32>, untagged_return_slots: Ptr<i32>, total_return_slots: Ptr<i32>) = iterate_signature_impl_canonical_value_type_signature_hasher);
rt::forward!(Ptr<FunctionSig> as IterateSignatureImpl: iterate_signature_impl(sig: Self, extra_callable_param: bool, locations: Ptr<SignatureHasher>, untagged_parameter_slots: Ptr<i32>, total_parameter_slots: Ptr<i32>, untagged_return_slots: Ptr<i32>, total_return_slots: Ptr<i32>) = iterate_signature_impl_function_sig_signature_hasher);
rt::forward!(Ptr<CanonicalSig> as IterateSignatureImpl: iterate_signature_impl(sig: Self, extra_callable_param: bool, locations: Ptr<SignatureHasher>, untagged_parameter_slots: Ptr<i32>, total_parameter_slots: Ptr<i32>, untagged_return_slots: Ptr<i32>, total_return_slots: Ptr<i32>) = iterate_signature_impl_canonical_sig);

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
/// {get_wasm_call_descriptor} would assign, and collect the counts of
/// tagged/untagged parameters in registers and on the stack, respectively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureHasher {
    pub params: SignatureHasherCounts,
    pub rets: SignatureHasherCounts,
}
// Make sure we can return the full result (params + results) in a uint64_t.
const _: () = assert!(SignatureHasher::TOTAL_WIDTH * 2 <= 64);
// Also, we use ~uint64_t{0} as an invalid signature marker, so make sure that
// this can't be a valid signature.
const _: () = assert!(SignatureHasher::TOTAL_WIDTH * 2 < 64);
// Make sure we chose the bit fields large enough.
const _: () = assert!(rt::len(GP_PARAM_REGISTERS.p()) <= BitField::<u32, 0, 3, usize>::NUM_VALUES);
const _: () = assert!(rt::len(GP_PARAM_REGISTERS.p()) <= BitField::<u32, 3, 3, usize>::NUM_VALUES);
const _: () = assert!(rt::len(GP_RETURN_REGISTERS.p()) <= BitField::<u32, 0, 3, usize>::NUM_VALUES);
const _: () = assert!(rt::len(GP_RETURN_REGISTERS.p()) <= BitField::<u32, 3, 3, usize>::NUM_VALUES);
const _: () = assert!(V8_MAX_WASM_FUNCTION_PARAMS <= BitField::<u32, 17, 10, usize>::NUM_VALUES);
const _: () = assert!(V8_MAX_WASM_FUNCTION_RETURNS <= BitField::<u32, 17, 10, usize>::NUM_VALUES);

impl SignatureHasher {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            params: SignatureHasherCounts {
                tagged_in_reg: 0,
                untagged_in_reg: 0,
                tagged_on_stack: 0,
                untagged_on_stack: 0,
            },
            rets: SignatureHasherCounts {
                tagged_in_reg: 0,
                untagged_in_reg: 0,
                tagged_on_stack: 0,
                untagged_on_stack: 0,
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureHasherCounts {
    pub tagged_in_reg: i32,
    pub untagged_in_reg: i32,
    pub tagged_on_stack: i32,
    pub untagged_on_stack: i32,
}

impl SignatureHasherCounts {
    #[inline]
    pub unsafe fn get_hash(self) -> usize {
        BitField::<u32, 0, 3, usize>::encode_u32::<{ BitField::<u32, 0, 3, usize>::MAX }, { BIT_FIELD_SHIFT_0 }>(
            self.untagged_in_reg as u32,
        ) | BitField::<u32, 3, 3, usize>::encode_u32::<{ BitField::<u32, 3, 3, usize>::MAX }, { BIT_FIELD_SHIFT_3 }>(
            self.tagged_in_reg as u32,
        ) | BitField::<u32, 6, 11, usize>::encode_u32::<{ BitField::<u32, 6, 11, usize>::MAX }, { BIT_FIELD_SHIFT_6 }>(
            self.untagged_on_stack as u32,
        ) | BitField::<u32, 17, 10, usize>::encode_u32::<{ BitField::<u32, 17, 10, usize>::MAX }, { BIT_FIELD_SHIFT_17 }>(
            self.tagged_on_stack as u32,
        )
    }
}

impl SignatureHasher {
    #[inline]
    pub unsafe fn hash<SigType: Copy>(sig: Ptr<SigType>) -> usize
    where
        Ptr<SigType>: IterateSignatureImpl,
    {
        let mut hasher = Self::new();
        // It seems tempting to use the {total*_slots} return values here
        // to compute {hasher.*.tagged_on_stack}, but that would be
        // incorrect in the presence of padding slots (on arm64).
        // no extra callable parameter
        // total_parameter_slots
        // total_return_slots
        <Ptr<SigType> as IterateSignatureImpl>::iterate_signature_impl(
            sig,
            false,
            hasher.p(),
            hasher.params.untagged_on_stack.p(),
            Ptr::null(),
            hasher.rets.untagged_on_stack.p(),
            Ptr::null(),
        );
        hasher.get_hash()
    }

    #[inline]
    pub unsafe fn add_param_at(&self, index: usize, location: LinkageLocation) {
        if index == 0 {
            // Skip the instance object.
            return;
        }
        self.count_location(location, self.params.p());
    }

    #[inline]
    pub unsafe fn add_return_at(&self, index: usize, location: LinkageLocation) {
        self.count_location(location, self.rets.p());
    }

    pub const TOTAL_WIDTH: i32 = BitField::<u32, 17, 10, usize>::LAST_USED_BIT + 1;

    #[inline]
    pub unsafe fn get_hash(&self) -> usize { (self.rets.get_hash() << Self::TOTAL_WIDTH) | self.params.get_hash() }

    #[inline]
    pub unsafe fn count_location(&self, loc: LinkageLocation, counts: Ptr<SignatureHasherCounts>) {
        let type_ = loc.get_type();
        if !loc.is_register() {
            rt::dcheck!(loc.is_caller_frame_slot());
            // Tagged values always occupy exactly one stack slot, so counting
            // values is equivalent to counting slots here. {untagged_on_stack}
            // is still taken from {IterateSignatureImpl} because untagged values
            // (e.g. S128) can occupy multiple slots.
            if type_.IsTagged() {
                counts.m().tagged_on_stack = counts.tagged_on_stack.wrapping_add(1);
            }
            return;
        }
        if type_.IsTagged() {
            counts.m().tagged_in_reg = counts.tagged_in_reg.wrapping_add(1);
        } else if is_integral(type_.representation()) {
            counts.m().untagged_in_reg = counts.untagged_in_reg.wrapping_add(1);
        } else {
            rt::dcheck!(is_floating_point(type_.representation()));
            // No need to count FP registers.
        }
    }
}

pub trait IterateSignatureImpl: Sized {
    unsafe fn iterate_signature_impl(
        sig: Self,
        extra_callable_param: bool,
        locations: Ptr<SignatureHasher>,
        untagged_parameter_slots: Ptr<i32>,
        total_parameter_slots: Ptr<i32>,
        untagged_return_slots: Ptr<i32>,
        total_return_slots: Ptr<i32>,
    );
}
