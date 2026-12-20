// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::src::d8::copies::lib::__hash_table::{__hash_const_iterator_07e7, op_eq___hash_const_iterator_07e7_ref, op_ne};

#[inline(always)]
pub unsafe fn CmpEQImpl_6425(lhs: __hash_const_iterator_07e7, rhs: __hash_const_iterator_07e7) -> bool {
    op_eq___hash_const_iterator_07e7_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_dcb7(lhs: __hash_const_iterator_07e7, rhs: __hash_const_iterator_07e7) -> bool {
    op_ne(lhs, rhs)
}
