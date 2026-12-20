// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::lib::initializer_list::initializer_list;
use crate::src::base::hashing::Hasher;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::signature::{
    FixedSizeSignature0, FixedSizeSignature0ValueKind1, FixedSizeSignature0ValueKind2, FixedSizeSignature0ValueType1,
    FixedSizeSignature3ValueKind0, FixedSizeSignature3ValueType, FixedSizeSignature5_0, FixedSizeSignature5_1,
    FixedSizeSignature6_0, Signature, SignatureBuilderLocationSignature, SignatureBuilderMachineRepresentation,
};
use crate::src::copies::lib::algorithm::equal_value_type;
use crate::src::wasm::value_type::{IndependentValueType, ValueKind, ValueType};
use crate::src::zone::zone::Zone;

impl SignatureBuilderMachineRepresentation {
    #[inline]
    pub unsafe fn new_machine_representation(storage: *mut Zone, return_count: usize, parameter_count: usize) -> Self {
        let mut this = Self {
            return_count,
            parameter_count,
            rcursor: 0,
            pcursor: 0,
            sig: std::ptr::null_mut::<Signature<MachineRepresentation>>(),
            buffer: std::ptr::null_mut::<MachineRepresentation>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<Signature<MachineRepresentation>>() % align_of::<MachineRepresentation>();
        let allocated_bytes: usize = (size_of::<Signature<MachineRepresentation>>()
            + size_of::<Signature<MachineRepresentation>>() % align_of::<MachineRepresentation>())
        .wrapping_add(size_of::<MachineRepresentation>() * return_count.wrapping_add(parameter_count));
        let memory = Zone::allocate(storage, allocated_bytes);
        let rep_buffer = (memory as *mut u8).add(size_of::<Signature<MachineRepresentation>>()).add(padding);
        this.buffer = rep_buffer as *mut MachineRepresentation;
        this.sig = rt::new_at(
            memory as *mut Signature<MachineRepresentation>,
            Signature::<MachineRepresentation>::new(return_count, parameter_count, this.buffer),
        );
        this
    }
}

impl SignatureBuilderLocationSignature {
    #[inline]
    pub unsafe fn add_return_location_signature(this: *mut Self, val: LinkageLocation) {
        LinkageLocation::assign(
            (*this).buffer.add({
                let v = (*this).rcursor;
                (*this).rcursor = v.wrapping_add(1);
                v
            }),
            &raw const val,
        );
    }

    #[inline]
    pub unsafe fn add_return_at(this: *mut Self, index: usize, val: LinkageLocation) {
        LinkageLocation::assign((*this).buffer.add(index), &raw const val);
        (*this).rcursor = (*this).rcursor.max(index.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn add_param_location_signature(this: *mut Self, val: LinkageLocation) {
        LinkageLocation::assign(
            (*this).buffer.add((*this).return_count.wrapping_add({
                let v = (*this).pcursor;
                (*this).pcursor = v.wrapping_add(1);
                v
            })),
            &raw const val,
        );
    }

    #[inline]
    pub unsafe fn add_param_at(this: *mut Self, index: usize, val: LinkageLocation) {
        LinkageLocation::assign((*this).buffer.add((*this).return_count.wrapping_add(index)), &raw const val);
        (*this).pcursor = (*this).pcursor.max(index.wrapping_add(1));
    }
}

impl Signature<ValueType> {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        if this == other {
            return true;
        }
        if Self::parameter_count(this) != Self::parameter_count(other) {
            return false;
        }
        if Self::return_count(this) != Self::return_count(other) {
            return false;
        }
        equal_value_type(Self::all(this).begin(), Self::all(this).end(), Self::all(other).begin())
    }
}

pub unsafe fn hash_value(sig: *const Signature<ValueType>) -> usize {
    // Hash over all contained representations, plus the parameter count to
    // differentiate signatures with the same representation array but different
    // parameter/return count.
    (*Hasher::add_range::<ConstVector<ValueType>, ValueType>(
        Hasher::add::<usize>(&mut Hasher::new(), Signature::<ValueType>::parameter_count(sig)),
        Signature::<ValueType>::all(sig),
    ))
    .hash()
}

impl FixedSizeSignature0ValueKind1 {
    /// Add parameters to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn params_value_kind_1(
        ret: *mut FixedSizeSignature5_1,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
    ) {
        FixedSizeSignature5_1::construct_value_kind(
            ret,
            &raw const (*this).reps as *const ValueKind,
            initializer_list::<ValueKind> {
                __begin: &[param_types, param_types_2, param_types_3, param_types_4, param_types_5]
                    as *const [ValueKind; 5] as *const ValueKind,
                __size: 5,
            }
            .begin(),
        );
    }
}

impl FixedSizeSignature0ValueType1 {
    #[inline]
    pub unsafe fn params_independent_value_type(
        ret: *mut FixedSizeSignature3ValueType,
        this: *const Self,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
        param_types_3: IndependentValueType,
    ) {
        FixedSizeSignature3ValueType::construct(
            ret,
            &raw const (*this).reps as *const ValueType,
            initializer_list::<ValueType> {
                __begin: &[param_types.to_value_type(), param_types_2.to_value_type(), param_types_3.to_value_type()]
                    as *const [ValueType; 3] as *const ValueType,
                __size: 3,
            }
            .begin(),
        );
    }
}

impl FixedSizeSignature0<ValueKind> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Signature::<ValueKind>::new(0, 0, std::ptr::null::<ValueKind>()) } }

    /// Add return types.
    #[inline]
    pub unsafe fn returns_value_kind(
        ret: *mut FixedSizeSignature0ValueKind2,
        return_types: ValueKind,
        return_types_2: ValueKind,
    ) {
        FixedSizeSignature0ValueKind2::construct_value_kind(
            ret,
            initializer_list::<ValueKind> {
                __begin: &[return_types, return_types_2] as *const [ValueKind; 2] as *const ValueKind,
                __size: 2,
            }
            .begin(),
            std::ptr::null::<ValueKind>(),
        );
    }

    /// Add parameters.
    #[inline]
    pub unsafe fn params_value_kind_value_kind(
        ret: *mut FixedSizeSignature6_0,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
        param_types_6: ValueKind,
    ) {
        FixedSizeSignature6_0::construct_value_kind(
            ret,
            std::ptr::null::<ValueKind>(),
            initializer_list::<ValueKind> {
                __begin: &[param_types, param_types_2, param_types_3, param_types_4, param_types_5, param_types_6]
                    as *const [ValueKind; 6] as *const ValueKind,
                __size: 6,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn params_value_kind_0(
        ret: *mut FixedSizeSignature5_0,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
    ) {
        FixedSizeSignature5_0::construct_value_kind(
            ret,
            std::ptr::null::<ValueKind>(),
            initializer_list::<ValueKind> {
                __begin: &[param_types, param_types_2, param_types_3, param_types_4, param_types_5]
                    as *const [ValueKind; 5] as *const ValueKind,
                __size: 5,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn params_value_kind(
        ret: *mut FixedSizeSignature3ValueKind0,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
    ) {
        FixedSizeSignature3ValueKind0::construct_value_kind(
            ret,
            std::ptr::null::<ValueKind>(),
            initializer_list::<ValueKind> {
                __begin: &[param_types, param_types_2, param_types_3] as *const [ValueKind; 3] as *const ValueKind,
                __size: 3,
            }
            .begin(),
        );
    }
}

impl FixedSizeSignature0<ValueType> {
    #[inline]
    pub unsafe fn returns_0_independent_value_type(
        ret: *mut FixedSizeSignature0ValueType1,
        return_types: IndependentValueType,
    ) {
        FixedSizeSignature0ValueType1::construct(
            ret,
            initializer_list::<ValueType> {
                __begin: &[return_types.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            }
            .begin(),
            std::ptr::null::<ValueType>(),
        );
    }
}
