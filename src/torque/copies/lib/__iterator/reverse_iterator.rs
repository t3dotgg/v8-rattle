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

use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__tree::{__tree_iterator_a6cf, __tree_node_a8af};
use crate::lib::__utility::pair::pair;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator};
use crate::lib::string::string;
use crate::src::torque::earley_parser::Symbol;

impl reverse_iterator<__map_iterator<__tree_iterator_a6cf>> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_b306b(self) -> *mut pair<string, Symbol> {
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

impl reverse_iterator<__wrap_iter<*mut string>> {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self { Self::new(self.current.__Cr_op_sub_isize_const_d33c5(__n)) }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter::<*mut string>::op_sub_assign(&raw mut (*this).current, __n);
        this
    }
}

#[inline]
pub unsafe fn op_ne_e639(
    __x: reverse_iterator<__map_iterator<__tree_iterator_a6cf>>,
    __y: reverse_iterator<__map_iterator<__tree_iterator_a6cf>>,
) -> bool {
    __Cr_op_ne_T_T_c0603::<string, Symbol, __tree_node_a8af>(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_sub_45a0(
    __x: reverse_iterator<__wrap_iter<*mut string>>,
    __y: reverse_iterator<__wrap_iter<*mut string>>,
) -> isize {
    __Cr_op_sub_T_T_218_cf9af::<string>(__y.base(), __x.base())
}
