// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/back_insert_iterator.h

use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;

impl back_insert_iterator<vector_ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn op_assign_usize_ref(this: *mut Self, __value: usize) -> *mut Self {
        vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770((*this).container, __value);
        this
    }
}
