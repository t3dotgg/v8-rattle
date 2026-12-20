// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/erase_if_container.h

use crate::lib::__tree::{__tree_iterator_730f, __tree_node___value_type_i32_i32_void_ptr};
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_i32_i32};
use crate::src::maglev::maglev_kna_map::maglev_KnaMap_a6f8b;
use crate::test_::unittests::maglev::maglev_kna_map_unittest::KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_212;

pub unsafe fn __libcpp_erase_if_container<const N: usize, const M: usize>(
    __c: *mut map_i32_i32,
    __pred: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_212<maglev_KnaMap_a6f8b<i32, i32, N, M>>,
) -> usize {
    let old_size = map_i32_i32::size(__c);
    let last = map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(__c);
    let mut iter = map_i32_i32::begin::<__tree_node___value_type_i32_i32_void_ptr>(__c);
    while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(iter, last) {
        if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_212::<maglev_KnaMap_a6f8b<i32, i32, N, M>>::call(
            __pred,
            __map_iterator::<__tree_iterator_730f>::__Cr_op_deref_const_a5d6b(&raw const iter),
        ) {
            iter = map_i32_i32::__Cr_erase_T_e90f1::<__tree_node___value_type_i32_i32_void_ptr>(__c, iter);
        } else {
            __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut iter);
        }
    }
    old_size.wrapping_sub(map_i32_i32::size(__c))
}
