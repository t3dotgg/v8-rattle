// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/ostreams.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__iterator::access::{__Cr_begin_T_42_2d1ad, __Cr_end_T_57_dd621};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::src::utils::ostreams::PrintIteratorRange;

/// Print any collection which can be iterated via std::begin and std::end.
/// {Iterator} is the common type of {std::begin} and {std::end} called on a
/// {const T&}. This function is only instantiable if that type exists.
pub unsafe fn PrintCollection_initializer_list_string(
    collection: initializer_list<string>,
) -> PrintIteratorRange<*const string> {
    PrintIteratorRange::<*const string>::new(
        __Cr_begin_T_42_2d1ad::<string>(collection),
        __Cr_end_T_57_dd621::<string>(collection),
    )
}

pub unsafe fn op_shl_const_string_ptr(
    os: *mut ostream,
    range: *const PrintIteratorRange<*const string>,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while it != (*range).end {
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, separator), it);
        it = it.add(1);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}

pub unsafe fn op_shl___wrap_iter_const_string_ptr(
    os: *mut ostream,
    range: *const PrintIteratorRange<__wrap_iter<*const string>>,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while !__Cr_op_eq_T_T_1f82b::<string>(it, (*range).end) {
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, separator), it.op_deref());
        __wrap_iter::<*const string>::__Cr_op_inc_9f5ff(&raw mut it);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}
