// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_iterator.h

use crate::lib::__iterator::reverse_iterator::{reverse_iterator, reverse_iterator___wrap_iter_string_ptr};
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_a6cf};
use crate::lib::__utility::pair::pair_const_string_Symbol;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator};
use crate::lib::string::basic_string;
use crate::opaque::__value_type_string_Symbol;
use crate::src::torque::earley_parser::Symbol;

impl reverse_iterator<__map_iterator<__tree_iterator_a6cf>> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_b306b(self) -> *mut pair_const_string_Symbol {
        let mut tmp = self.current;
        __map_iterator::<__tree_iterator_a6cf>::__Cr_op_deref_const_c8ca7(
            __map_iterator::<__tree_iterator_a6cf>::__Cr_op_dec_35e5d(&raw mut tmp),
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_a25af(this: *mut Self) -> *mut Self {
        __map_iterator::<__tree_iterator_a6cf>::__Cr_op_dec_35e5d(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self { Self::new(self.current.__Cr_op_sub_isize_const_d33c5(__n)) }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter::<*mut basic_string<i8>>::op_sub_assign(&raw mut (*this).current, __n);
        this
    }
}

#[inline]
pub unsafe fn op_ne_e639(
    __x: reverse_iterator<__map_iterator<__tree_iterator_a6cf>>,
    __y: reverse_iterator<__map_iterator<__tree_iterator_a6cf>>,
) -> bool {
    __Cr_op_ne_T_T_c0603::<
        basic_string<i8>,
        Symbol,
        __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol>,
    >(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_sub_45a0(
    __x: reverse_iterator___wrap_iter_string_ptr,
    __y: reverse_iterator___wrap_iter_string_ptr,
) -> isize {
    __Cr_op_sub_T_T_218_cf9af::<basic_string<i8>>(__y.base(), __x.base())
}
