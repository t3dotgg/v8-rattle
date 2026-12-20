// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/parameter-difference.h

use crate::lib::optional::{NULLOPT, optional};
use crate::lib::vector::{TypeVector, VectorTypePtr};
use crate::src::base::logging::unreachable;
use crate::src::torque::copies::lib::optional::{eq_type, ne};
use crate::src::torque::types::{Type, is_assignable_from};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterDifference {
    /// Pointwise difference between call arguments and a signature.
    /// {std::nullopt} means that an implicit conversion was necessary,
    /// otherwise we store the supertype found in the signature.
    pub difference: VectorTypePtr,
}

impl ParameterDifference {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorTypePtr::destroy_3(&raw mut (*this).difference); }

    #[inline]
    pub unsafe fn new(to: *const TypeVector, from: *const TypeVector) -> Self {
        let mut this = Self { difference: VectorTypePtr::new() };
        let _part = rt::part(&raw mut this.difference);
        // DCHECK_EQ(to.size(), from.size());
        let mut i: usize = 0;
        while i < TypeVector::size(to) {
            rt::ok!(Self::add_parameter(&raw mut this, *TypeVector::index(to, i), *TypeVector::index(from, i)));
            i += 1;
        }
        this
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
        // DCHECK_EQ(difference.size(), other.difference.size());
        let mut better_parameter_found = false;
        let mut i: usize = 0;
        while i < VectorTypePtr::size(&raw const (*this).difference) {
            let mut a = *VectorTypePtr::index(&raw const (*this).difference, i);
            let mut b = *VectorTypePtr::index(&raw const (*other).difference, i);
            if !eq_type(&raw const a, &raw const b) {
                if a.to_bool()
                    && b.to_bool()
                    && ne(&raw const a, &raw const b)
                    && Type::dyn_is_subtype_of(*optional::deref_mut(&raw mut a), *optional::deref_mut(&raw mut b))
                {
                    // DCHECK(!(*b)->IsSubtypeOf(*a));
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
        if Type::dyn_is_subtype_of(from, to) {
            VectorTypePtr::push_back_move_6(&raw mut (*this).difference, optional::from_value_ref(to));
        } else if rt::ok!(is_assignable_from(to, from)) {
            VectorTypePtr::push_back_move_6(
                &raw mut (*this).difference,
                optional::<*const Type>::from_nullopt_t_nullopt_t(NULLOPT),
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
