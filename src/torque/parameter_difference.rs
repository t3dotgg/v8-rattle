// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/parameter-difference.h

use crate::lib::optional::{NULLOPT, optional};
use crate::lib::vector::{VectorTypePtrAllocator, VectorTypePtrOptionalAllocator};
use crate::src::base::logging::unreachable;
use crate::src::torque::copies::lib::optional::{eq_type, ne};
use crate::src::torque::types::{Type, TypeVtable, is_assignable_from};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterDifference {
    /// Pointwise difference between call arguments and a signature.
    /// {std::nullopt} means that an implicit conversion was necessary,
    /// otherwise we store the supertype found in the signature.
    pub difference: VectorTypePtrOptionalAllocator,
}

impl ParameterDifference {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorTypePtrOptionalAllocator::destroy_3(&raw mut (*this).difference); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, to: *const VectorTypePtrAllocator, from: *const VectorTypePtrAllocator) {
        (*this).difference = VectorTypePtrOptionalAllocator::new();
        let _part = rt::part(&raw mut (*this).difference);
        let mut i: usize = 0;
        while i < VectorTypePtrAllocator::size(to) {
            rt::ok!(Self::add_parameter(
                this,
                *VectorTypePtrAllocator::index_const(to, i),
                *VectorTypePtrAllocator::index_const(from, i)
            ));
            i += 1;
        }
    }

    /// An overload is selected if it is strictly better than all alternatives.
    /// This means that it has to be strictly better in at least one parameter,
    /// and better or equally good in all others.
    ///
    /// When comparing a pair of corresponding parameters of two overloads...
    /// ... they are considered equally good if:
    ///     - They are equal.
    ///     - Both require some implicit conversion.
    /// ... one is considered better if:
    ///     - It is a strict subtype of the other.
    ///     - It doesn't require an implicit conversion, while the other does.
    #[inline]
    pub unsafe fn strictly_better_than(this: *const Self, other: *const Self) -> bool {
        let mut better_parameter_found = false;
        let mut i: usize = 0;
        while i < VectorTypePtrOptionalAllocator::size(&raw const (*this).difference) {
            let mut a = *VectorTypePtrOptionalAllocator::index_const(&raw const (*this).difference, i);
            let mut b = *VectorTypePtrOptionalAllocator::index_const(&raw const (*other).difference, i);
            if !eq_type(&raw const a, &raw const b) {
                if a.to_bool() && b.to_bool() && ne(&raw const a, &raw const b) && {
                    let object = *optional::<*const Type>::deref_mut(&raw mut a);
                    ((**(object as *const *const TypeVtable)).is_subtype_of)(
                        object,
                        *optional::<*const Type>::deref_mut(&raw mut b),
                    )
                } {
                    better_parameter_found = true;
                } else if a.to_bool() && !b.to_bool() {
                    better_parameter_found = true;
                } else {
                    return false;
                }
            }
            i += 1;
        }
        better_parameter_found
    }

    #[inline]
    pub unsafe fn add_parameter(this: *mut Self, to: *const Type, from: *const Type) {
        if ((**(from as *const *const TypeVtable)).is_subtype_of)(from, to) {
            VectorTypePtrOptionalAllocator::push_back_move_move_5(
                &raw mut (*this).difference,
                optional::<*const Type>::from_v_ref(to),
            );
        } else if rt::ok!(is_assignable_from(to, from)) {
            VectorTypePtrOptionalAllocator::push_back_move_move_5(
                &raw mut (*this).difference,
                optional::<*const Type>::from_nullopt_t_nullopt_t_2(NULLOPT),
            );
        } else {
            unreachable!();
        }
    }
}

impl rt::Destroy for ParameterDifference {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterDifference) { ParameterDifference::destroy(this) }
}
