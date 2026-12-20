// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/parameter-difference.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{vector_const_Type_ptr, vector_optional_const_Type_ptr};
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::copies::lib::__optional::comparison::{
    op_eq_const_Type_ptr_const_Type_ptr_0, op_ne_const_Type_ptr_const_Type_ptr_0,
};
use crate::src::torque::types::{IsAssignableFrom, Type, Type_vtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterDifference {
    /// Pointwise difference between call arguments and a signature.
    /// {std::nullopt} means that an implicit conversion was necessary,
    /// otherwise we store the supertype found in the signature.
    pub difference_: vector_optional_const_Type_ptr,
}

impl rt::Destroy for ParameterDifference {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterDifference) { ParameterDifference::dtor(this) }
}

impl ParameterDifference {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_optional_const_Type_ptr::__Cr_dtor_29b11(&raw mut (*this).difference_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, to: *const vector_const_Type_ptr, from: *const vector_const_Type_ptr) {
        (*this).difference_ = vector_optional_const_Type_ptr::new();
        let _part = rt::part(&raw mut (*this).difference_);
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(to) {
            rt::ok!(Self::AddParameter(
                this,
                *vector_const_Type_ptr::op_index_const(to, i),
                *vector_const_Type_ptr::op_index_const(from, i)
            ));
            i = i.wrapping_add(1);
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
    pub unsafe fn StrictlyBetterThan(this: *const Self, other: *const Self) -> bool {
        let mut better_parameter_found = false;
        let mut i: usize = 0;
        while i < vector_optional_const_Type_ptr::size(&raw const (*this).difference_) {
            let mut a = *vector_optional_const_Type_ptr::op_index_const(&raw const (*this).difference_, i);
            let mut b = *vector_optional_const_Type_ptr::op_index_const(&raw const (*other).difference_, i);
            if !op_eq_const_Type_ptr_const_Type_ptr_0(&raw const a, &raw const b) {
                if a.__Cr_to_bool_const_b2e93()
                    && b.__Cr_to_bool_const_b2e93()
                    && op_ne_const_Type_ptr_const_Type_ptr_0(&raw const a, &raw const b)
                    && {
                        let this_1 = *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut a);
                        ((**(this_1 as *const *const Type_vtable)).IsSubtypeOf)(
                            this_1,
                            *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut b),
                        )
                    }
                {
                    better_parameter_found = true;
                } else if a.__Cr_to_bool_const_b2e93() && !b.__Cr_to_bool_const_b2e93() {
                    better_parameter_found = true;
                } else {
                    return false;
                }
            }
            i = i.wrapping_add(1);
        }
        better_parameter_found
    }

    #[inline]
    pub unsafe fn AddParameter(this: *mut Self, to: *const Type, from: *const Type) {
        if ((**(from as *const *const Type_vtable)).IsSubtypeOf)(from, to) {
            vector_optional_const_Type_ptr::__Cr_push_back_T_208ff(
                &raw mut (*this).difference_,
                __Cr_optional_15d95::<*const Type>::__Cr_new_T_389_124fd(to),
            );
        } else if rt::ok!(IsAssignableFrom(to, from)) {
            vector_optional_const_Type_ptr::__Cr_push_back_T_208ff(
                &raw mut (*this).difference_,
                __Cr_optional_15d95::<*const Type>::__Cr_new_nullopt_t_f9edb(nullopt),
            );
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}
