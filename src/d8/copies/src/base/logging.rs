// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::lib::hash_table::{__hash_const_iterator, __hash_node, eq_hash_const_iterator, ne_hash_const_iterator};
use crate::src::d8::d8::DynamicImportData;

#[inline(always)]
pub unsafe fn cmp_eq_impl(
    lhs: __hash_const_iterator<*mut __hash_node<*mut DynamicImportData, *mut DynamicImportData>>,
    rhs: __hash_const_iterator<*mut __hash_node<*mut DynamicImportData, *mut DynamicImportData>>,
) -> bool {
    eq_hash_const_iterator::<*mut DynamicImportData, *mut DynamicImportData>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl(
    lhs: __hash_const_iterator<*mut __hash_node<*mut DynamicImportData, *mut DynamicImportData>>,
    rhs: __hash_const_iterator<*mut __hash_node<*mut DynamicImportData, *mut DynamicImportData>>,
) -> bool {
    ne_hash_const_iterator::<*mut DynamicImportData, *mut DynamicImportData>(lhs, rhs)
}
