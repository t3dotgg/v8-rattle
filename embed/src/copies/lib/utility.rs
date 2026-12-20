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
use crate::lib::tuple::TupleIsolateMove;
use crate::lib::utility::PairFn_3;

impl PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void> {
    #[inline]
    pub unsafe fn new_fn_2() -> Self { Self { first: None, second: ptr::null_mut() } }
}

impl pair<usize, Global<Context>> {
    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_isolate(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut usize>,
        __second_args: *mut TupleIsolateMove,
        p4: __integer_sequence_0,
        p5: __integer_sequence_2,
    ) -> Self {
        Self {
            first: *get_mut_tuple_ref_3(__first_args),
            second: Global::with_isolate(*get_mut_0_5(__second_args), *get_mut_1_5(__second_args)),
        }
    }
}
