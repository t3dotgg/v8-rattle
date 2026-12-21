// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::lib::map::{
    MapConstIteratorStringConst, MapHit, MapI32StringView, MapStringConst, MapUsizeVector,
    MapValueCompareI8CharTraitsStringConst,
};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeI32StringView, TreeNodeStringConst};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2};
use crate::lib::utility::PIECEWISE_CONSTRUCT_STATIC;
use rt::{Place as _, Ptr, Text as _};

impl MapValueCompareI8CharTraitsStringConst {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> { self.p() }
}

impl MapStringConst {
    #[inline]
    pub unsafe fn begin(&self) -> MapConstIteratorStringConst {
        MapConstIteratorStringConst::from___value_type(self.__tree.begin::<TreeNodeStringConst>())
    }

    pub unsafe fn index(&self, __k: Ptr<string>) -> Ptr<string> {
        self.__tree
            .__emplace_unique_tuple_tuple(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

impl rt::Destroy for MapHit {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapHit) { MapHit::destroy(&*this) }
}

impl rt::Destroy for MapI32StringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32StringView) {
        MapI32StringView::destroy_3::<allocator<TreeNodeI32StringView>>(&*this)
    }
}

impl rt::Destroy for MapUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapUsizeVector) { MapUsizeVector::destroy(&*this) }
}
