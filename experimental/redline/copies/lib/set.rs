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

use crate::experimental::redline::copies::lib::__tree::__tree_string_less_allocator_string;
use crate::lib::__functional::operations::less;
use crate::lib::__tree::__tree_const_iterator_string_3d7e;
use crate::lib::__utility::pair::pair_3654;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;
use crate::src::copies::lib::__tree::__tree_u32_less_u32_allocator_u32;
use crate::src::copies::lib::set::set_u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_string_less {
    pub __tree_: __tree_string_less_allocator_string,
}

impl set_string_less {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_string_less_allocator_string::ctor(&raw mut (*this).__tree_, rt::zeroed!(less));
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __s: *mut Self) -> *mut Self {
        __tree_string_less_allocator_string::op_assign(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_string_less_allocator_string::dtor(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_iterator_string_d3f1_60cae(
            __tree_string_less_allocator_string::end(&raw mut (*this).__tree_),
        )
    }
}

impl set_u32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __tree_u32_less_u32_allocator_u32::size(&raw const (*this).__tree_) == 0
    }
}

impl set_string_less {
    #[inline]
    pub unsafe fn emplace_string_view_ref(this: *mut Self, __args: *mut string_view) -> pair_3654 {
        pair_3654::new_3b76(__tree_string_less_allocator_string::__emplace_unique_string_view_ref(
            &raw mut (*this).__tree_,
            __args,
        ))
    }
}

impl set_u32 {
    #[inline]
    pub unsafe fn insert___wrap_iter_u32_ptr(
        this: *mut Self,
        __first: __wrap_iter_u32_ptr,
        __last: __wrap_iter_u32_ptr,
    ) {
        __tree_u32_less_u32_allocator_u32::__insert_range_unique_bb9b(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_string_less {
    // set operations:
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_iterator_string_d3f1_60cae(
            __tree_string_less_allocator_string::find_string(&raw mut (*this).__tree_, __k),
        )
    }
}
