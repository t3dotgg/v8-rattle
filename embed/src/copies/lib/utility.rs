//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h, third_party/libc++/src/include/__utility/exchange.h, third_party/libc++/src/include/__utility/in_place.h, third_party/libc++/src/include/__utility/integer_sequence.h, third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/swap.h, third_party/libc++/src/include/__utility/try_key_extraction.h
// What libv8.so has in another form than src/copies/lib/utility.rs, or alone.

use super::*;
use crate::lib::utility::PairFn;

impl PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>> {
    #[inline]
    pub unsafe fn new_fn_2() -> Self { Self { first: None, second: Ptr::null() } }
}
