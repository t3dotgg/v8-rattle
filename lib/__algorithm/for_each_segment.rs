//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/for_each_segment.h

use crate::src::copies::lib::__algorithm::move_::{
    __move_impl__ClassicAlgPolicy_call_b94c_Lambda, __move_impl__ClassicAlgPolicy_call_f0f5_Lambda,
};
use crate::src::copies::lib::__algorithm::move_backward::{
    __move_backward_impl__ClassicAlgPolicy_call_0616_Lambda, __move_backward_impl__ClassicAlgPolicy_call_680b_Lambda,
};
use crate::src::copies::lib::deque::{
    __deque_iterator_31f5, __deque_iterator_fe89, __segmented_iterator_traits_2ba1, __segmented_iterator_traits_8568,
};

#[inline]
pub unsafe fn __for_each_segment_2658(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __func: __move_impl__ClassicAlgPolicy_call_b94c_Lambda,
) {
    let mut sfirst = __segmented_iterator_traits_8568::__segment(__first);
    let slast = __segmented_iterator_traits_8568::__segment(__last);
    // We are in a single segment, so we might not be at the beginning or end
    if sfirst == slast {
        __move_impl__ClassicAlgPolicy_call_b94c_Lambda::call(
            &raw const __func,
            __segmented_iterator_traits_8568::__local(__first),
            __segmented_iterator_traits_8568::__local(__last),
        );
        return;
    }
    // We have more than one segment. Iterate over the first segment, since we might not start at the beginning
    __move_impl__ClassicAlgPolicy_call_b94c_Lambda::call(
        &raw const __func,
        __segmented_iterator_traits_8568::__local(__first),
        __segmented_iterator_traits_8568::__end(sfirst),
    );
    sfirst = sfirst.add(1);
    // iterate over the segments which are guaranteed to be completely in the range
    while sfirst != slast {
        __move_impl__ClassicAlgPolicy_call_b94c_Lambda::call(
            &raw const __func,
            __segmented_iterator_traits_8568::__begin(sfirst),
            __segmented_iterator_traits_8568::__end(sfirst),
        );
        sfirst = sfirst.add(1);
    }
    // iterate over the last segment
    __move_impl__ClassicAlgPolicy_call_b94c_Lambda::call(
        &raw const __func,
        __segmented_iterator_traits_8568::__begin(sfirst),
        __segmented_iterator_traits_8568::__local(__last),
    );
}

#[inline]
pub unsafe fn __for_each_segment_c9ef(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __func: __move_impl__ClassicAlgPolicy_call_f0f5_Lambda,
) {
    let mut sfirst = __segmented_iterator_traits_2ba1::__segment(__first);
    let slast = __segmented_iterator_traits_2ba1::__segment(__last);
    // We are in a single segment, so we might not be at the beginning or end
    if sfirst == slast {
        __move_impl__ClassicAlgPolicy_call_f0f5_Lambda::call(
            &raw const __func,
            __segmented_iterator_traits_2ba1::__local(__first),
            __segmented_iterator_traits_2ba1::__local(__last),
        );
        return;
    }
    // We have more than one segment. Iterate over the first segment, since we might not start at the beginning
    __move_impl__ClassicAlgPolicy_call_f0f5_Lambda::call(
        &raw const __func,
        __segmented_iterator_traits_2ba1::__local(__first),
        __segmented_iterator_traits_2ba1::__end(sfirst),
    );
    sfirst = sfirst.add(1);
    // iterate over the segments which are guaranteed to be completely in the range
    while sfirst != slast {
        __move_impl__ClassicAlgPolicy_call_f0f5_Lambda::call(
            &raw const __func,
            __segmented_iterator_traits_2ba1::__begin(sfirst),
            __segmented_iterator_traits_2ba1::__end(sfirst),
        );
        sfirst = sfirst.add(1);
    }
    // iterate over the last segment
    __move_impl__ClassicAlgPolicy_call_f0f5_Lambda::call(
        &raw const __func,
        __segmented_iterator_traits_2ba1::__begin(sfirst),
        __segmented_iterator_traits_2ba1::__local(__last),
    );
}

#[inline]
pub unsafe fn __for_each_segment_backward_1b66(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __func: __move_backward_impl__ClassicAlgPolicy_call_0616_Lambda,
) {
    let sfirst = __segmented_iterator_traits_8568::__segment(__first);
    let mut slast = __segmented_iterator_traits_8568::__segment(__last);
    // We are in a single segment, so we might not be at the beginning or end
    if sfirst == slast {
        __move_backward_impl__ClassicAlgPolicy_call_0616_Lambda::call(
            &raw const __func,
            __segmented_iterator_traits_8568::__local(__first),
            __segmented_iterator_traits_8568::__local(__last),
        );
        return;
    }
    // We have more than one segment. Iterate over the last segment, since we might not start at the end
    __move_backward_impl__ClassicAlgPolicy_call_0616_Lambda::call(
        &raw const __func,
        __segmented_iterator_traits_8568::__begin(slast),
        __segmented_iterator_traits_8568::__local(__last),
    );
    slast = slast.sub(1);
    // iterate over the segments which are guaranteed to be completely in the range
    while sfirst != slast {
        __move_backward_impl__ClassicAlgPolicy_call_0616_Lambda::call(
            &raw const __func,
            __segmented_iterator_traits_8568::__begin(slast),
            __segmented_iterator_traits_8568::__end(slast),
        );
        slast = slast.sub(1);
    }
    // iterate over the first segment
    __move_backward_impl__ClassicAlgPolicy_call_0616_Lambda::call(
        &raw const __func,
        __segmented_iterator_traits_8568::__local(__first),
        __segmented_iterator_traits_8568::__end(slast),
    );
}

#[inline]
pub unsafe fn __for_each_segment_backward_f52c(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __func: __move_backward_impl__ClassicAlgPolicy_call_680b_Lambda,
) {
    let sfirst = __segmented_iterator_traits_2ba1::__segment(__first);
    let mut slast = __segmented_iterator_traits_2ba1::__segment(__last);
    // We are in a single segment, so we might not be at the beginning or end
    if sfirst == slast {
        __move_backward_impl__ClassicAlgPolicy_call_680b_Lambda::call(
            &raw const __func,
            __segmented_iterator_traits_2ba1::__local(__first),
            __segmented_iterator_traits_2ba1::__local(__last),
        );
        return;
    }
    // We have more than one segment. Iterate over the last segment, since we might not start at the end
    __move_backward_impl__ClassicAlgPolicy_call_680b_Lambda::call(
        &raw const __func,
        __segmented_iterator_traits_2ba1::__begin(slast),
        __segmented_iterator_traits_2ba1::__local(__last),
    );
    slast = slast.sub(1);
    // iterate over the segments which are guaranteed to be completely in the range
    while sfirst != slast {
        __move_backward_impl__ClassicAlgPolicy_call_680b_Lambda::call(
            &raw const __func,
            __segmented_iterator_traits_2ba1::__begin(slast),
            __segmented_iterator_traits_2ba1::__end(slast),
        );
        slast = slast.sub(1);
    }
    // iterate over the first segment
    __move_backward_impl__ClassicAlgPolicy_call_680b_Lambda::call(
        &raw const __func,
        __segmented_iterator_traits_2ba1::__local(__first),
        __segmented_iterator_traits_2ba1::__end(slast),
    );
}
