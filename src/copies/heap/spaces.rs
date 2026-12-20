// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/spaces-inl.h, src/heap/spaces.h

use crate::src::heap::large_page::LargePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::spaces::PageIteratorImpl;

impl PageIteratorImpl<LargePage> {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn internal_op_inc_3275c(this: *mut Self) -> *mut Self {
        (*this).p_ = LargePage::next_page_const((*this).p_);
        this
    }
}

impl PageIteratorImpl<NormalPage> {
    #[inline]
    pub unsafe fn internal_op_inc_91afd(this: *mut Self) -> *mut Self {
        (*this).p_ = NormalPage::next_page_const((*this).p_);
        this
    }

    #[inline]
    pub unsafe fn internal_op_post_inc_i32_32e5e(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::internal_op_inc_91afd(this);
        tmp
    }

    #[inline]
    pub unsafe fn op_eq(self, rhs: Self) -> bool { rhs.p_ == self.p_ }
}

impl PageIteratorImpl<LargePage, *mut LargePage> {
    #[inline]
    pub unsafe fn internal_op_inc_79d15(this: *mut Self) -> *mut Self {
        (*this).p_ = LargePage::next_page((*this).p_);
        this
    }

    #[inline]
    pub unsafe fn internal_op_post_inc_i32_b3744(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::internal_op_inc_79d15(this);
        tmp
    }
}

impl PageIteratorImpl<NormalPage, *mut NormalPage> {
    #[inline]
    pub unsafe fn internal_op_inc_eee87(this: *mut Self) -> *mut Self {
        (*this).p_ = NormalPage::next_page((*this).p_);
        this
    }

    #[inline]
    pub unsafe fn internal_op_post_inc_i32_97e02(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::internal_op_inc_eee87(this);
        tmp
    }
}
