// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::lib::__hash_table::{__Cr_op_eq_T_T_6fbb5, __Cr_op_ne_T_T_abc4b, __hash_const_iterator_07e7};
use crate::src::d8::d8::DynamicImportData;

#[inline(always)]
pub unsafe fn CmpEQImpl_6425(lhs: __hash_const_iterator_07e7, rhs: __hash_const_iterator_07e7) -> bool {
    __Cr_op_eq_T_T_6fbb5::<*mut DynamicImportData, *mut DynamicImportData>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_dcb7(lhs: __hash_const_iterator_07e7, rhs: __hash_const_iterator_07e7) -> bool {
    __Cr_op_ne_T_T_abc4b::<*mut DynamicImportData, *mut DynamicImportData>(lhs, rhs)
}
