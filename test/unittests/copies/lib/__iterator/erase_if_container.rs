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

use crate::src::copies::lib::map::{__map_iterator_8192, map_i32_i32, op_ne___map_iterator_8192_ref};
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_212,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_212,
};

pub unsafe fn __Cr___libcpp_erase_if_container_map_i32_i32_Lambda_map_i32_i32_ref_Lambda_ref_26_bacb5(
    __c: *mut map_i32_i32,
    __pred: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_212,
) -> usize {
    let old_size = map_i32_i32::size(__c);
    let last = map_i32_i32::end(__c);
    let mut iter = map_i32_i32::begin(__c);
    while op_ne___map_iterator_8192_ref(iter, last) {
        if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_212::call_pair_const_i32_i32(
            __pred,
            __map_iterator_8192::op_deref(&raw const iter),
        ) {
            iter = map_i32_i32::erase___map_iterator_8192(__c, iter);
        } else {
            __map_iterator_8192::op_inc(&raw mut iter);
        }
    }
    old_size.wrapping_sub(map_i32_i32::size(__c))
}

pub unsafe fn __Cr___libcpp_erase_if_container_map_i32_i32_Lambda_map_i32_i32_ref_Lambda_ref_26_55b7b(
    __c: *mut map_i32_i32,
    __pred: *mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_212,
) -> usize {
    let old_size = map_i32_i32::size(__c);
    let last = map_i32_i32::end(__c);
    let mut iter = map_i32_i32::begin(__c);
    while op_ne___map_iterator_8192_ref(iter, last) {
        if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_212::call_pair_const_i32_i32(
            __pred,
            __map_iterator_8192::op_deref(&raw const iter),
        ) {
            iter = map_i32_i32::erase___map_iterator_8192(__c, iter);
        } else {
            __map_iterator_8192::op_inc(&raw mut iter);
        }
    }
    old_size.wrapping_sub(map_i32_i32::size(__c))
}
