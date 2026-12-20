// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/distance.h

use crate::lib::__iterator::distance::ranges___distance;
use crate::lib::__ranges::iota_view::{iota_view_i32_i32___iterator, op_sub};
use crate::src::base::threaded_list::ThreadedListBase_Variable_EmptyBase_Iterator_;
use crate::src::codegen::handler_table::HandlerTable_LookupReturn_Iterator_;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::spaces::PageIteratorImpl;

#[inline]
pub unsafe fn __distance_Iterator__0(
    __first: HandlerTable_LookupReturn_Iterator_,
    __last: HandlerTable_LookupReturn_Iterator_,
) -> isize {
    __last.op_sub(__first)
}

#[inline]
pub unsafe fn __distance_Iterator__Iterator_(
    mut __first: ThreadedListBase_Variable_EmptyBase_Iterator_,
    __last: ThreadedListBase_Variable_EmptyBase_Iterator_,
) -> isize {
    let mut r: isize = 0;
    while !__first.op_eq(__last) {
        r = r.wrapping_add(1);
        ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_b4e7(
    mut __first: PageIteratorImpl<NormalPage, *const NormalPage>,
    __last: PageIteratorImpl<NormalPage, *const NormalPage>,
) -> isize {
    let mut r: isize = 0;
    while __first.internal_op_ne_T_const_fff1b(__last) {
        r = r.wrapping_add(1);
        PageIteratorImpl::<NormalPage, *const NormalPage>::internal_op_inc_91afd(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __Cr_distance_Iterator__Iterator__Iterator__73_2cc99(
    __first: HandlerTable_LookupReturn_Iterator_,
    __last: HandlerTable_LookupReturn_Iterator_,
) -> isize {
    __distance_Iterator__0(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_Iterator__Iterator__Iterator__73_ad7c5(
    __first: ThreadedListBase_Variable_EmptyBase_Iterator_,
    __last: ThreadedListBase_Variable_EmptyBase_Iterator_,
) -> isize {
    __distance_Iterator__Iterator_(__first, __last)
}

#[inline]
pub unsafe fn distance_ConstPageIterator(
    __first: PageIteratorImpl<NormalPage, *const NormalPage>,
    __last: PageIteratorImpl<NormalPage, *const NormalPage>,
) -> isize {
    __distance_b4e7(__first, __last)
}

impl ranges___distance {
    #[inline]
    pub unsafe fn call_LoopInfo_ptr_ref_4672(self, __first: *const LoopInfo, __last: *const LoopInfo) -> isize {
        rt::ptr_diff(__last, __first)
    }

    #[inline]
    pub unsafe fn call___iterator_ref___iterator(
        self,
        __first: iota_view_i32_i32___iterator,
        __last: iota_view_i32_i32___iterator,
    ) -> isize {
        op_sub(__last, __first)
    }
}
