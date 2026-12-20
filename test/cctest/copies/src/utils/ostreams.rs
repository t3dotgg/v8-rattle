// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/ostreams.h

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::string::basic_string;
use crate::src::utils::ostreams::{PrintIteratorRange, PrintIteratorRangeString};

pub unsafe fn print_string_string_ptr(
    os: *mut basic_ostream,
    range: *const PrintIteratorRange<*const basic_string<i8>>,
) -> *mut basic_ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    print_str(os, (*range).start_bracket);
    let mut it = (*range).start;
    while it != (*range).end {
        print_string(print_str(os, separator), it);
        it = it.add(1);
        separator = (*range).separator;
    }
    print_str(os, (*range).end_bracket);
    os
}

pub unsafe fn print_string_string_ptr___wrap_iter(
    os: *mut basic_ostream,
    range: *const PrintIteratorRangeString,
) -> *mut basic_ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    print_str(os, (*range).start_bracket);
    let mut it = (*range).start;
    while !eq_wrap_iter_wrap_iter::<basic_string<i8>>(it, (*range).end) {
        print_string(print_str(os, separator), it.deref());
        __wrap_iter::<*const basic_string<i8>>::inc(&raw mut it);
        separator = (*range).separator;
    }
    print_str(os, (*range).end_bracket);
    os
}
