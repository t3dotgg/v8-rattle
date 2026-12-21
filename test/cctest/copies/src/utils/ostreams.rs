// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/ostreams.h

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::src::utils::ostreams::PrintIteratorRange;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn print_string(os: Ptr<ostream>, range: Ptr<PrintIteratorRange<Ptr<string>>>) -> Ptr<ostream> {
    let mut separator = Ptr::new(rt::EMPTY.as_ptr());
    print_str(os, range.start_bracket);
    let mut it = range.start;
    while it != range.end {
        crate::lib::ostream::print_string(print_str(os, separator), it);
        it = it.add(1);
        separator = range.separator;
    }
    print_str(os, range.end_bracket);
    os
}

pub unsafe fn print_string_wrap_iter(
    os: Ptr<ostream>,
    range: Ptr<PrintIteratorRange<__wrap_iter<Ptr<string>>>>,
) -> Ptr<ostream> {
    let mut separator = Ptr::new(rt::EMPTY.as_ptr());
    print_str(os, range.start_bracket);
    let it = range.start;
    while !eq_wrap_iter(it, range.end) {
        crate::lib::ostream::print_string(print_str(os, separator), it.deref());
        it.inc();
        separator = range.separator;
    }
    print_str(os, range.end_bracket);
    os
}
