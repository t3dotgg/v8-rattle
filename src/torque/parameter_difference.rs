// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/parameter-difference.h

use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::vector::{TypeVector, VectorTypePtr};
use crate::src::base::logging::unreachable;
use crate::src::torque::copies::lib::optional::{eq_type, ne};
use crate::src::torque::types::{Type, is_assignable_from};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn destroy(&self) { self.difference.destroy_3(); }

    #[inline]
    pub unsafe fn new(to: Ptr<TypeVector>, from: Ptr<TypeVector>) -> Self {
        let mut this = Self { difference: VectorTypePtr::new() };
        let _part = rt::part(this.difference.p());
        // DCHECK_EQ(to.size(), from.size());
        let mut i: usize = 0;
        while i < to.size() {
            rt::ok!(this.add_parameter(*to.index(i), *from.index(i)));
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
    pub unsafe fn strictly_better_than(&self, other: Ptr<Self>) -> bool {
        // DCHECK_EQ(difference.size(), other.difference.size());
        let mut better_parameter_found = false;
        let mut i: usize = 0;
        while i < self.difference.size() {
            let a = *self.difference.index(i);
            let b = *other.difference.index(i);
            if !eq_type(a.p(), b.p()) {
                if a.to_bool() && b.to_bool() && ne(a.p(), b.p()) && (*a.deref_mut()).dyn_is_subtype_of(*b.deref_mut())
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
    pub unsafe fn add_parameter(&self, to: Ptr<Type>, from: Ptr<Type>) {
        if from.dyn_is_subtype_of(to) {
            self.difference.push_back_move_4(optional_2::from_value_2(to));
        } else if rt::ok!(is_assignable_from(to, from)) {
            self.difference.push_back_move_4(optional_2::<Ptr<Type>>::from_nullopt_t(NULLOPT));
        } else {
            unreachable!();
        }
    }
}

impl rt::Destroy for ParameterDifference {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterDifference) { ParameterDifference::destroy(&*this) }
}
