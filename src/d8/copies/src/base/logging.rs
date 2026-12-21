// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::lib::hash_table::{__hash_const_iterator, __hash_node, eq_hash_const_iterator, ne_hash_const_iterator};
use crate::src::d8::d8::DynamicImportData;
use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn cmp_eq_impl(
    lhs: __hash_const_iterator<Ptr<__hash_node<Ptr<DynamicImportData>, Ptr<DynamicImportData>>>>,
    rhs: __hash_const_iterator<Ptr<__hash_node<Ptr<DynamicImportData>, Ptr<DynamicImportData>>>>,
) -> bool {
    eq_hash_const_iterator(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl(
    lhs: __hash_const_iterator<Ptr<__hash_node<Ptr<DynamicImportData>, Ptr<DynamicImportData>>>>,
    rhs: __hash_const_iterator<Ptr<__hash_node<Ptr<DynamicImportData>, Ptr<DynamicImportData>>>>,
) -> bool {
    ne_hash_const_iterator(lhs, rhs)
}
