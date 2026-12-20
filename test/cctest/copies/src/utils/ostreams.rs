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
use crate::lib::string::basic_string;
use crate::src::utils::ostreams::{PrintIteratorRange, PrintIteratorRange___wrap_iter_const_string_ptr};

/// Print any collection which can be iterated via std::begin and std::end.
/// {Iterator} is the common type of {std::begin} and {std::end} called on a
/// {const T&}. This function is only instantiable if that type exists.
pub unsafe fn PrintCollection_initializer_list_string(
    collection: initializer_list<basic_string<i8>>,
) -> PrintIteratorRange<*const basic_string<i8>> {
    PrintIteratorRange::<*const basic_string<i8>>::new(
        __Cr_begin_T_42_2d1ad::<basic_string<i8>>(collection),
        __Cr_end_T_57_dd621::<basic_string<i8>>(collection),
    )
}

pub unsafe fn op_shl_const_string_ptr(
    os: *mut ostream,
    range: *const PrintIteratorRange<*const basic_string<i8>>,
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
    range: *const PrintIteratorRange___wrap_iter_const_string_ptr,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while !__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(it, (*range).end) {
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, separator), it.op_deref());
        __wrap_iter::<*const basic_string<i8>>::__Cr_op_inc_9f5ff(&raw mut it);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}
