// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::test_::common::copies::lib::__functional::operations::less_UntypedFunctionMockerBase_ptr;
use crate::test_::common::copies::lib::__tree::{
    __tree_518b, __tree_Expectation_Less_709c, __tree_const_iterator_Expectation_9f63, __tree_const_iterator_bcc8,
};
use crate::test_::common::copies::lib::__utility::pair::{pair_3e92, pair_fc43};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, Expectation_Less, UntypedFunctionMockerBase,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_Expectation_Less {
    pub __tree_: __tree_Expectation_Less_709c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_UntypedFunctionMockerBase_ptr {
    pub __tree_: __tree_518b,
}

impl set_Expectation_Less {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Expectation_Less_709c::ctor(&raw mut (*this).__tree_, rt::zeroed!(Expectation_Less));
    }
}

impl set_UntypedFunctionMockerBase_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_518b::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_UntypedFunctionMockerBase_ptr));
    }
}

impl set_Expectation_Less {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Expectation_Less_709c::dtor(&raw mut (*this).__tree_); }
}

impl set_UntypedFunctionMockerBase_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_518b::dtor(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_bcc8 {
        __tree_const_iterator_bcc8::new(__tree_518b::begin(&raw mut (*this).__tree_))
    }
}

impl set_Expectation_Less {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_Expectation_9f63 {
        __tree_Expectation_Less_709c::begin(&raw const (*this).__tree_)
    }
}

impl set_UntypedFunctionMockerBase_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_bcc8 {
        __tree_const_iterator_bcc8::new(__tree_518b::end(&raw mut (*this).__tree_))
    }
}

impl set_Expectation_Less {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_Expectation_9f63 {
        __tree_Expectation_Less_709c::end(&raw const (*this).__tree_)
    }
}

impl set_UntypedFunctionMockerBase_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_518b::size(&raw const (*this).__tree_) == 0 }
}

impl set_Expectation_Less {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const Expectation) -> pair_fc43 {
        pair_fc43::new_cce7(__tree_Expectation_Less_709c::__emplace_unique_Expectation_ref(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl set_UntypedFunctionMockerBase_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *mut UntypedFunctionMockerBase) -> pair_3e92 {
        pair_3e92::new_df25(__tree_518b::__emplace_unique_4061(&raw mut (*this).__tree_, __v))
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut UntypedFunctionMockerBase) -> usize {
        __tree_518b::__erase_unique_UntypedFunctionMockerBase_ptr(&raw mut (*this).__tree_, __k)
    }
}
