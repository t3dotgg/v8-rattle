// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/signature-hashing.h

use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_17, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_6, BitFieldU32_0_3_2, BitFieldU32_17,
    BitFieldU32_3_3_2, BitFieldU32_6_11_2,
};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, is_any_tagged, is_integral};
use crate::src::codegen::register::add_argument_padding_slots;
use crate::src::codegen::signature::{AddParamAt, AddReturnAt, Signature, SignatureBuilderLocationSignature};
use crate::src::codegen::x64::register_x64::JS_FUNCTION_REGISTER;
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType, ValueType, ValueTypeBase};
use crate::src::wasm::wasm_limits::{V8_MAX_WASM_FUNCTION_PARAMS, V8_MAX_WASM_FUNCTION_RETURNS};
use crate::src::wasm::wasm_linkage::{
    FP_PARAM_REGISTERS, FP_RETURN_REGISTERS, GP_PARAM_REGISTERS, GP_RETURN_REGISTERS, LinkageLocationAllocator,
    SIMD128_PARAM_REGISTERS, SIMD128_RETURN_REGISTERS,
};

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
///    void AddParamAt(size_t index, LinkageLocation location);
///    void AddReturnAt(size_t index, LinkageLocation location);
/// {extra_callable_param} configures adding the implicit "callable" parameter
/// that import call wrappers have, hard-coded to use the JS_FUNCTION_REGISTER.
pub unsafe fn iterate_signature_impl<ResultCollector: Copy>(
    sig: *const Signature<ValueType>,
    extra_callable_param: bool,
    locations: *mut ResultCollector,
    untagged_parameter_slots: *mut i32,
    total_parameter_slots: *mut i32,
    untagged_return_slots: *mut i32,
    total_return_slots: *mut i32,
) where
    ResultCollector: AddParamAt + AddReturnAt,
{
    let params_slot_offset: i32 = 0;
    let mut params = LinkageLocationAllocator::new::<6, 6>(
        GP_PARAM_REGISTERS.p(),
        FP_PARAM_REGISTERS.p(),
        *SIMD128_PARAM_REGISTERS.p(),
        params_slot_offset,
    );
    // The instance object.
    <ResultCollector as AddParamAt>::add_param_at(
        locations,
        0,
        LinkageLocationAllocator::next(&raw mut params, MachineRepresentation::TaggedPointer),
    );
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = Signature::<ValueType>::parameter_count(sig);
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = get_machine_representation(Signature::<ValueType>::get_param(sig, i).base);
        // Skip tagged parameters (e.g. any-ref).
        if is_any_tagged(param) {
            has_tagged_param = true;
            continue;
        }
        <ResultCollector as AddParamAt>::add_param_at(
            locations,
            i + param_offset,
            LinkageLocationAllocator::next(&raw mut params, param),
        );
    }
    LinkageLocationAllocator::end_slot_area(&raw mut params); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots = LinkageLocationAllocator::num_stack_slots(&raw const params);
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = get_machine_representation(Signature::<ValueType>::get_param(sig, i).base);
            if !is_any_tagged(param) {
                // Skip untagged parameters.
                continue;
            }
            <ResultCollector as AddParamAt>::add_param_at(
                locations,
                i + param_offset,
                LinkageLocationAllocator::next(&raw mut params, param),
            );
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        <ResultCollector as AddParamAt>::add_param_at(
            locations,
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::for_register(JS_FUNCTION_REGISTER.base.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = add_argument_padding_slots(LinkageLocationAllocator::num_stack_slots(&raw const params));
    if !total_parameter_slots.is_null() {
        *total_parameter_slots = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let mut rets = LinkageLocationAllocator::new::<2, 2>(
        GP_RETURN_REGISTERS.p(),
        FP_RETURN_REGISTERS.p(),
        *SIMD128_RETURN_REGISTERS.p(),
        params_stack_height,
    );
    let return_count = Signature::<ValueType>::return_count(sig);
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = get_machine_representation(Signature::<ValueType>::get_return(sig, i).base);
        if is_any_tagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        <ResultCollector as AddReturnAt>::add_return_at(
            locations,
            i,
            LinkageLocationAllocator::next(&raw mut rets, ret_),
        );
    }
    LinkageLocationAllocator::end_slot_area(&raw mut rets); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots = LinkageLocationAllocator::num_stack_slots(&raw const rets);
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = get_machine_representation(Signature::<ValueType>::get_return(sig, i).base);
            if !is_any_tagged(ret_) {
                continue;
            }
            <ResultCollector as AddReturnAt>::add_return_at(
                locations,
                i,
                LinkageLocationAllocator::next(&raw mut rets, ret_),
            );
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots = LinkageLocationAllocator::num_stack_slots(&raw const rets);
    }
}

pub trait IterateSignatureImpl<ResultCollector>: Sized {
    unsafe fn iterate_signature_impl(
        sig: Self,
        extra_callable_param: bool,
        locations: *mut ResultCollector,
        untagged_parameter_slots: *mut i32,
        total_parameter_slots: *mut i32,
        untagged_return_slots: *mut i32,
        total_return_slots: *mut i32,
    );
}

pub unsafe fn iterate_signature_impl_machine_signature(
    sig: *const Signature<MachineType>,
    extra_callable_param: bool,
    locations: *mut SignatureBuilderLocationSignature,
    untagged_parameter_slots: *mut i32,
    total_parameter_slots: *mut i32,
    untagged_return_slots: *mut i32,
    total_return_slots: *mut i32,
) {
    let params_slot_offset: i32 = 0;
    let mut params = LinkageLocationAllocator::new::<6, 6>(
        GP_PARAM_REGISTERS.p(),
        FP_PARAM_REGISTERS.p(),
        *SIMD128_PARAM_REGISTERS.p(),
        params_slot_offset,
    );
    // The instance object.
    SignatureBuilderLocationSignature::add_param_at(
        locations,
        0,
        LinkageLocationAllocator::next(&raw mut params, MachineRepresentation::TaggedPointer),
    );
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = Signature::<MachineType>::parameter_count(sig);
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = get_machine_representation_machine_type(Signature::<MachineType>::get_param(sig, i));
        // Skip tagged parameters (e.g. any-ref).
        if is_any_tagged(param) {
            has_tagged_param = true;
            continue;
        }
        SignatureBuilderLocationSignature::add_param_at(
            locations,
            i + param_offset,
            LinkageLocationAllocator::next(&raw mut params, param),
        );
    }
    LinkageLocationAllocator::end_slot_area(&raw mut params); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots = LinkageLocationAllocator::num_stack_slots(&raw const params);
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = get_machine_representation_machine_type(Signature::<MachineType>::get_param(sig, i));
            if !is_any_tagged(param) {
                // Skip untagged parameters.
                continue;
            }
            SignatureBuilderLocationSignature::add_param_at(
                locations,
                i + param_offset,
                LinkageLocationAllocator::next(&raw mut params, param),
            );
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        SignatureBuilderLocationSignature::add_param_at(
            locations,
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::for_register(JS_FUNCTION_REGISTER.base.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = add_argument_padding_slots(LinkageLocationAllocator::num_stack_slots(&raw const params));
    if !total_parameter_slots.is_null() {
        *total_parameter_slots = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let mut rets = LinkageLocationAllocator::new::<2, 2>(
        GP_RETURN_REGISTERS.p(),
        FP_RETURN_REGISTERS.p(),
        *SIMD128_RETURN_REGISTERS.p(),
        params_stack_height,
    );
    let return_count = Signature::<MachineType>::return_count(sig);
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = get_machine_representation_machine_type(Signature::<MachineType>::get_return(sig, i));
        if is_any_tagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        SignatureBuilderLocationSignature::add_return_at(
            locations,
            i,
            LinkageLocationAllocator::next(&raw mut rets, ret_),
        );
    }
    LinkageLocationAllocator::end_slot_area(&raw mut rets); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots = LinkageLocationAllocator::num_stack_slots(&raw const rets);
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = get_machine_representation_machine_type(Signature::<MachineType>::get_return(sig, i));
            if !is_any_tagged(ret_) {
                continue;
            }
            SignatureBuilderLocationSignature::add_return_at(
                locations,
                i,
                LinkageLocationAllocator::next(&raw mut rets, ret_),
            );
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots = LinkageLocationAllocator::num_stack_slots(&raw const rets);
    }
}

pub unsafe fn iterate_signature_impl_canonical_value_type<ResultCollector: Copy>(
    sig: *const Signature<CanonicalValueType>,
    extra_callable_param: bool,
    locations: *mut ResultCollector,
    untagged_parameter_slots: *mut i32,
    total_parameter_slots: *mut i32,
    untagged_return_slots: *mut i32,
    total_return_slots: *mut i32,
) where
    ResultCollector: AddParamAt + AddReturnAt,
{
    let params_slot_offset: i32 = 0;
    let mut params = LinkageLocationAllocator::new::<6, 6>(
        GP_PARAM_REGISTERS.p(),
        FP_PARAM_REGISTERS.p(),
        *SIMD128_PARAM_REGISTERS.p(),
        params_slot_offset,
    );
    // The instance object.
    <ResultCollector as AddParamAt>::add_param_at(
        locations,
        0,
        LinkageLocationAllocator::next(&raw mut params, MachineRepresentation::TaggedPointer),
    );
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = Signature::<CanonicalValueType>::parameter_count(sig);
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = get_machine_representation(Signature::<CanonicalValueType>::get_param(sig, i).base);
        // Skip tagged parameters (e.g. any-ref).
        if is_any_tagged(param) {
            has_tagged_param = true;
            continue;
        }
        <ResultCollector as AddParamAt>::add_param_at(
            locations,
            i + param_offset,
            LinkageLocationAllocator::next(&raw mut params, param),
        );
    }
    LinkageLocationAllocator::end_slot_area(&raw mut params); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots = LinkageLocationAllocator::num_stack_slots(&raw const params);
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = get_machine_representation(Signature::<CanonicalValueType>::get_param(sig, i).base);
            if !is_any_tagged(param) {
                // Skip untagged parameters.
                continue;
            }
            <ResultCollector as AddParamAt>::add_param_at(
                locations,
                i + param_offset,
                LinkageLocationAllocator::next(&raw mut params, param),
            );
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        <ResultCollector as AddParamAt>::add_param_at(
            locations,
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::for_register(JS_FUNCTION_REGISTER.base.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = add_argument_padding_slots(LinkageLocationAllocator::num_stack_slots(&raw const params));
    if !total_parameter_slots.is_null() {
        *total_parameter_slots = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let mut rets = LinkageLocationAllocator::new::<2, 2>(
        GP_RETURN_REGISTERS.p(),
        FP_RETURN_REGISTERS.p(),
        *SIMD128_RETURN_REGISTERS.p(),
        params_stack_height,
    );
    let return_count = Signature::<CanonicalValueType>::return_count(sig);
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = get_machine_representation(Signature::<CanonicalValueType>::get_return(sig, i).base);
        if is_any_tagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        <ResultCollector as AddReturnAt>::add_return_at(
            locations,
            i,
            LinkageLocationAllocator::next(&raw mut rets, ret_),
        );
    }
    LinkageLocationAllocator::end_slot_area(&raw mut rets); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots = LinkageLocationAllocator::num_stack_slots(&raw const rets);
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = get_machine_representation(Signature::<CanonicalValueType>::get_return(sig, i).base);
            if !is_any_tagged(ret_) {
                continue;
            }
            <ResultCollector as AddReturnAt>::add_return_at(
                locations,
                i,
                LinkageLocationAllocator::next(&raw mut rets, ret_),
            );
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots = LinkageLocationAllocator::num_stack_slots(&raw const rets);
    }
}

pub unsafe fn iterate_signature_impl_canonical_sig(
    sig: *const CanonicalSig,
    extra_callable_param: bool,
    locations: *mut SignatureHasher,
    untagged_parameter_slots: *mut i32,
    total_parameter_slots: *mut i32,
    untagged_return_slots: *mut i32,
    total_return_slots: *mut i32,
) {
    let params_slot_offset: i32 = 0;
    let mut params = LinkageLocationAllocator::new::<6, 6>(
        GP_PARAM_REGISTERS.p(),
        FP_PARAM_REGISTERS.p(),
        *SIMD128_PARAM_REGISTERS.p(),
        params_slot_offset,
    );
    // The instance object.
    SignatureHasher::add_param_at(
        locations,
        0,
        LinkageLocationAllocator::next(&raw mut params, MachineRepresentation::TaggedPointer),
    );
    let param_offset: usize = 1; // Actual params start here.
    // Parameters are separated into two groups (first all untagged, then all
    // tagged parameters). This allows for easy iteration of tagged parameters
    // during frame iteration. It also allows for easy signature verification
    // based on counts.
    let parameter_count = Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>);
    let mut has_tagged_param = false;
    for i in 0..parameter_count {
        let param = get_machine_representation(
            Signature::<CanonicalValueType>::get_param(sig as *const Signature<CanonicalValueType>, i).base,
        );
        // Skip tagged parameters (e.g. any-ref).
        if is_any_tagged(param) {
            has_tagged_param = true;
            continue;
        }
        SignatureHasher::add_param_at(
            locations,
            i + param_offset,
            LinkageLocationAllocator::next(&raw mut params, param),
        );
    }
    LinkageLocationAllocator::end_slot_area(&raw mut params); // End the untagged area. Tagged slots come after.
    if !untagged_parameter_slots.is_null() {
        *untagged_parameter_slots = LinkageLocationAllocator::num_stack_slots(&raw const params);
    }
    if has_tagged_param {
        for i in 0..parameter_count {
            let param = get_machine_representation(
                Signature::<CanonicalValueType>::get_param(sig as *const Signature<CanonicalValueType>, i).base,
            );
            if !is_any_tagged(param) {
                // Skip untagged parameters.
                continue;
            }
            SignatureHasher::add_param_at(
                locations,
                i + param_offset,
                LinkageLocationAllocator::next(&raw mut params, param),
            );
        }
    }
    // Import call wrappers have an additional (implicit) parameter, the callable.
    // For consistency with JS, we use the JSFunction register.
    if extra_callable_param {
        SignatureHasher::add_param_at(
            locations,
            parameter_count.wrapping_add(param_offset),
            LinkageLocation::for_register(JS_FUNCTION_REGISTER.base.code() as i32, MachineType::TaggedPointer()),
        );
    }
    let params_stack_height = add_argument_padding_slots(LinkageLocationAllocator::num_stack_slots(&raw const params));
    if !total_parameter_slots.is_null() {
        *total_parameter_slots = params_stack_height;
    }
    // Add return location(s).
    // For efficient signature verification, order results by taggedness, such
    // that all untagged results appear first in registers and on the stack,
    // followed by tagged results. That way, we can simply check the size of
    // each section, rather than needing a bit map.
    let mut rets = LinkageLocationAllocator::new::<2, 2>(
        GP_RETURN_REGISTERS.p(),
        FP_RETURN_REGISTERS.p(),
        *SIMD128_RETURN_REGISTERS.p(),
        params_stack_height,
    );
    let return_count = Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>);
    let mut has_tagged_result = false;
    for i in 0..return_count {
        let ret_ = get_machine_representation(
            Signature::<CanonicalValueType>::get_return(sig as *const Signature<CanonicalValueType>, i).base,
        );
        if is_any_tagged(ret_) {
            has_tagged_result = true;
            continue;
        }
        SignatureHasher::add_return_at(locations, i, LinkageLocationAllocator::next(&raw mut rets, ret_));
    }
    LinkageLocationAllocator::end_slot_area(&raw mut rets); // End the untagged area.
    if !untagged_return_slots.is_null() {
        *untagged_return_slots = LinkageLocationAllocator::num_stack_slots(&raw const rets);
    }
    if has_tagged_result {
        for i in 0..return_count {
            let ret_ = get_machine_representation(
                Signature::<CanonicalValueType>::get_return(sig as *const Signature<CanonicalValueType>, i).base,
            );
            if !is_any_tagged(ret_) {
                continue;
            }
            SignatureHasher::add_return_at(locations, i, LinkageLocationAllocator::next(&raw mut rets, ret_));
        }
    }
    if !total_return_slots.is_null() {
        *total_return_slots = LinkageLocationAllocator::num_stack_slots(&raw const rets);
    }
}

impl<ResultCollector: Copy> IterateSignatureImpl<ResultCollector> for *const Signature<ValueType>
where
    ResultCollector: AddParamAt + AddReturnAt,
{
    #[inline(always)]
    unsafe fn iterate_signature_impl(
        sig: Self,
        extra_callable_param: bool,
        locations: *mut ResultCollector,
        untagged_parameter_slots: *mut i32,
        total_parameter_slots: *mut i32,
        untagged_return_slots: *mut i32,
        total_return_slots: *mut i32,
    ) {
        iterate_signature_impl::<ResultCollector>(
            sig,
            extra_callable_param,
            locations,
            untagged_parameter_slots,
            total_parameter_slots,
            untagged_return_slots,
            total_return_slots,
        )
    }
}

impl IterateSignatureImpl<SignatureBuilderLocationSignature> for *const Signature<MachineType> {
    #[inline(always)]
    unsafe fn iterate_signature_impl(
        sig: Self,
        extra_callable_param: bool,
        locations: *mut SignatureBuilderLocationSignature,
        untagged_parameter_slots: *mut i32,
        total_parameter_slots: *mut i32,
        untagged_return_slots: *mut i32,
        total_return_slots: *mut i32,
    ) {
        iterate_signature_impl_machine_signature(
            sig,
            extra_callable_param,
            locations,
            untagged_parameter_slots,
            total_parameter_slots,
            untagged_return_slots,
            total_return_slots,
        )
    }
}

impl<ResultCollector: Copy> IterateSignatureImpl<ResultCollector> for *const Signature<CanonicalValueType>
where
    ResultCollector: AddParamAt + AddReturnAt,
{
    #[inline(always)]
    unsafe fn iterate_signature_impl(
        sig: Self,
        extra_callable_param: bool,
        locations: *mut ResultCollector,
        untagged_parameter_slots: *mut i32,
        total_parameter_slots: *mut i32,
        untagged_return_slots: *mut i32,
        total_return_slots: *mut i32,
    ) {
        iterate_signature_impl_canonical_value_type::<ResultCollector>(
            sig,
            extra_callable_param,
            locations,
            untagged_parameter_slots,
            total_parameter_slots,
            untagged_return_slots,
            total_return_slots,
        )
    }
}

impl IterateSignatureImpl<SignatureHasher> for *const CanonicalSig {
    #[inline(always)]
    unsafe fn iterate_signature_impl(
        sig: Self,
        extra_callable_param: bool,
        locations: *mut SignatureHasher,
        untagged_parameter_slots: *mut i32,
        total_parameter_slots: *mut i32,
        untagged_return_slots: *mut i32,
        total_return_slots: *mut i32,
    ) {
        iterate_signature_impl_canonical_sig(
            sig,
            extra_callable_param,
            locations,
            untagged_parameter_slots,
            total_parameter_slots,
            untagged_return_slots,
            total_return_slots,
        )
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
const _: () = assert!(rt::len(GP_PARAM_REGISTERS.p()) <= BitFieldU32_0_3_2::NUM_VALUES);
const _: () = assert!(rt::len(GP_PARAM_REGISTERS.p()) <= BitFieldU32_3_3_2::NUM_VALUES);
const _: () = assert!(rt::len(GP_RETURN_REGISTERS.p()) <= BitFieldU32_0_3_2::NUM_VALUES);
const _: () = assert!(rt::len(GP_RETURN_REGISTERS.p()) <= BitFieldU32_3_3_2::NUM_VALUES);
const _: () = assert!(V8_MAX_WASM_FUNCTION_PARAMS <= BitFieldU32_17::NUM_VALUES);
const _: () = assert!(V8_MAX_WASM_FUNCTION_RETURNS <= BitFieldU32_17::NUM_VALUES);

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
        BitFieldU32_0_3_2::encode_u32_3::<{ BitFieldU32_0_3_2::MAX }, { BIT_FIELD_SHIFT_0 }>(
            self.untagged_in_reg as u32,
        ) | BitFieldU32_3_3_2::encode_u32_3::<{ BitFieldU32_3_3_2::MAX }, { BIT_FIELD_SHIFT_3 }>(
            self.tagged_in_reg as u32,
        ) | BitFieldU32_6_11_2::encode_u32_3::<{ BitFieldU32_6_11_2::MAX }, { BIT_FIELD_SHIFT_6 }>(
            self.untagged_on_stack as u32,
        ) | BitFieldU32_17::encode_u32_3::<{ BitFieldU32_17::MAX }, { BIT_FIELD_SHIFT_17 }>(self.tagged_on_stack as u32)
    }
}

impl SignatureHasher {
    #[inline]
    pub unsafe fn hash<SigType: Copy>(sig: *const SigType) -> usize
    where
        *const SigType: IterateSignatureImpl<Self>,
    {
        let mut hasher = Self::new();
        // It seems tempting to use the {total*_slots} return values here
        // to compute {hasher.*.tagged_on_stack}, but that would be
        // incorrect in the presence of padding slots (on arm64).
        // no extra callable parameter
        // total_parameter_slots
        // total_return_slots
        <*const SigType as IterateSignatureImpl<Self>>::iterate_signature_impl(
            sig,
            false,
            &raw mut hasher,
            &raw mut hasher.params.untagged_on_stack,
            std::ptr::null_mut::<i32>(),
            &raw mut hasher.rets.untagged_on_stack,
            std::ptr::null_mut::<i32>(),
        );
        Self::get_hash(&raw const hasher)
    }

    #[inline]
    pub unsafe fn add_param_at(this: *mut Self, index: usize, location: LinkageLocation) {
        if index == 0 {
            // Skip the instance object.
            return;
        }
        Self::count_location(this, location, &raw mut (*this).params);
    }

    #[inline]
    pub unsafe fn add_return_at(this: *mut Self, index: usize, location: LinkageLocation) {
        Self::count_location(this, location, &raw mut (*this).rets);
    }

    pub const TOTAL_WIDTH: i32 = BitFieldU32_17::LAST_USED_BIT + 1;

    #[inline]
    pub unsafe fn get_hash(this: *const Self) -> usize {
        ((*this).rets.get_hash() << Self::TOTAL_WIDTH) | (*this).params.get_hash()
    }

    #[inline]
    pub unsafe fn count_location(this: *mut Self, loc: LinkageLocation, counts: *mut SignatureHasherCounts) {
        let type_ = loc.get_type();
        if !loc.is_register() {
            // Tagged values always occupy exactly one stack slot, so counting
            // values is equivalent to counting slots here. {untagged_on_stack}
            // is still taken from {IterateSignatureImpl} because untagged values
            // (e.g. S128) can occupy multiple slots.
            if type_.IsTagged() {
                (*counts).tagged_on_stack = (*counts).tagged_on_stack.wrapping_add(1);
            }
            return;
        }
        if type_.IsTagged() {
            (*counts).tagged_in_reg = (*counts).tagged_in_reg.wrapping_add(1);
        } else if is_integral(type_.representation()) {
            (*counts).untagged_in_reg = (*counts).untagged_in_reg.wrapping_add(1);
        } else {
            // No need to count FP registers.
        }
    }
}

impl AddParamAt for SignatureHasher {
    #[inline(always)]
    unsafe fn add_param_at(this: *mut Self, index: usize, location: LinkageLocation) {
        SignatureHasher::add_param_at(this, index, location)
    }
}

impl AddReturnAt for SignatureHasher {
    #[inline(always)]
    unsafe fn add_return_at(this: *mut Self, index: usize, location: LinkageLocation) {
        SignatureHasher::add_return_at(this, index, location)
    }
}
