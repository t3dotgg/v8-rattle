// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/ostreams.h

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::src::utils::ostreams::PrintIteratorRange;

pub unsafe fn print_string(os: *mut ostream, range: *const PrintIteratorRange<*const string>) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    print_str(os, (*range).start_bracket);
    let mut it = (*range).start;
    while it != (*range).end {
        crate::lib::ostream::print_string(print_str(os, separator), it);
        it = it.add(1);
        separator = (*range).separator;
    }
    print_str(os, (*range).end_bracket);
    os
}

pub unsafe fn print_string_wrap_iter(
    os: *mut ostream,
    range: *const PrintIteratorRange<__wrap_iter<*const string>>,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    print_str(os, (*range).start_bracket);
    let mut it = (*range).start;
    while !eq_wrap_iter_wrap_iter::<string>(it, (*range).end) {
        crate::lib::ostream::print_string(print_str(os, separator), it.deref());
        __wrap_iter::<*const string>::inc(&raw mut it);
        separator = (*range).separator;
    }
    print_str(os, (*range).end_bracket);
    os
}
