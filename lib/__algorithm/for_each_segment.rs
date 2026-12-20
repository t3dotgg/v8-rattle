//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/for_each_segment.h

use crate::lib::__algorithm::move_::__move_impl_call_Lambda;
use crate::lib::__algorithm::move_backward::__move_backward_impl_call_Lambda;
use crate::lib::deque::{__deque_iterator_31f5, __deque_iterator_fe89, __segmented_iterator_traits};

// __for_each_segment is a utility function for optimizing iterating over segmented iterators linearly.
// __first and __last are expected to be a segmented range. __func is expected to take a range of local iterators.
// Anything that is returned from __func is ignored.

#[inline]
pub unsafe fn __for_each_segment_2658(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __func: __move_impl_call_Lambda<__deque_iterator_fe89>,
) {
    let mut sfirst = __segmented_iterator_traits::<__deque_iterator_fe89>::__segment(__first);
    let slast = __segmented_iterator_traits::<__deque_iterator_fe89>::__segment(__last);
    // We are in a single segment, so we might not be at the beginning or end
    if sfirst == slast {
        __move_impl_call_Lambda::<__deque_iterator_fe89>::call_pair_Nestability_unique_ptr_Task_ptr(
            &raw const __func,
            __segmented_iterator_traits::<__deque_iterator_fe89>::__local(__first),
            __segmented_iterator_traits::<__deque_iterator_fe89>::__local(__last),
        );
        return;
    }
    // We have more than one segment. Iterate over the first segment, since we might not start at the beginning
    __move_impl_call_Lambda::<__deque_iterator_fe89>::call_pair_Nestability_unique_ptr_Task_ptr(
        &raw const __func,
        __segmented_iterator_traits::<__deque_iterator_fe89>::__local(__first),
        __segmented_iterator_traits::<__deque_iterator_fe89>::__end::<32>(sfirst),
    );
    sfirst = sfirst.add(1);
    // iterate over the segments which are guaranteed to be completely in the range
    while sfirst != slast {
        __move_impl_call_Lambda::<__deque_iterator_fe89>::call_pair_Nestability_unique_ptr_Task_ptr(
            &raw const __func,
            __segmented_iterator_traits::<__deque_iterator_fe89>::__begin(sfirst),
            __segmented_iterator_traits::<__deque_iterator_fe89>::__end::<32>(sfirst),
        );
        sfirst = sfirst.add(1);
    }
    // iterate over the last segment
    __move_impl_call_Lambda::<__deque_iterator_fe89>::call_pair_Nestability_unique_ptr_Task_ptr(
        &raw const __func,
        __segmented_iterator_traits::<__deque_iterator_fe89>::__begin(sfirst),
        __segmented_iterator_traits::<__deque_iterator_fe89>::__local(__last),
    );
}

#[inline]
pub unsafe fn __for_each_segment_c9ef(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __func: __move_impl_call_Lambda<__deque_iterator_31f5>,
) {
    let mut sfirst = __segmented_iterator_traits::<__deque_iterator_31f5>::__segment(__first);
    let slast = __segmented_iterator_traits::<__deque_iterator_31f5>::__segment(__last);
    // We are in a single segment, so we might not be at the beginning or end
    if sfirst == slast {
        __move_impl_call_Lambda::<__deque_iterator_31f5>::call(
            &raw const __func,
            __segmented_iterator_traits::<__deque_iterator_31f5>::__local(__first),
            __segmented_iterator_traits::<__deque_iterator_31f5>::__local(__last),
        );
        return;
    }
    // We have more than one segment. Iterate over the first segment, since we might not start at the beginning
    __move_impl_call_Lambda::<__deque_iterator_31f5>::call(
        &raw const __func,
        __segmented_iterator_traits::<__deque_iterator_31f5>::__local(__first),
        __segmented_iterator_traits::<__deque_iterator_31f5>::__end::<64>(sfirst),
    );
    sfirst = sfirst.add(1);
    // iterate over the segments which are guaranteed to be completely in the range
    while sfirst != slast {
        __move_impl_call_Lambda::<__deque_iterator_31f5>::call(
            &raw const __func,
            __segmented_iterator_traits::<__deque_iterator_31f5>::__begin(sfirst),
            __segmented_iterator_traits::<__deque_iterator_31f5>::__end::<64>(sfirst),
        );
        sfirst = sfirst.add(1);
    }
    // iterate over the last segment
    __move_impl_call_Lambda::<__deque_iterator_31f5>::call(
        &raw const __func,
        __segmented_iterator_traits::<__deque_iterator_31f5>::__begin(sfirst),
        __segmented_iterator_traits::<__deque_iterator_31f5>::__local(__last),
    );
}

#[inline]
pub unsafe fn __for_each_segment_backward_1b66(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __func: __move_backward_impl_call_Lambda<__deque_iterator_fe89>,
) {
    let sfirst = __segmented_iterator_traits::<__deque_iterator_fe89>::__segment(__first);
    let mut slast = __segmented_iterator_traits::<__deque_iterator_fe89>::__segment(__last);
    // We are in a single segment, so we might not be at the beginning or end
    if sfirst == slast {
        __move_backward_impl_call_Lambda::<__deque_iterator_fe89>::call_pair_Nestability_unique_ptr_Task_ptr(
            &raw const __func,
            __segmented_iterator_traits::<__deque_iterator_fe89>::__local(__first),
            __segmented_iterator_traits::<__deque_iterator_fe89>::__local(__last),
        );
        return;
    }
    // We have more than one segment. Iterate over the last segment, since we might not start at the end
    __move_backward_impl_call_Lambda::<__deque_iterator_fe89>::call_pair_Nestability_unique_ptr_Task_ptr(
        &raw const __func,
        __segmented_iterator_traits::<__deque_iterator_fe89>::__begin(slast),
        __segmented_iterator_traits::<__deque_iterator_fe89>::__local(__last),
    );
    slast = slast.sub(1);
    // iterate over the segments which are guaranteed to be completely in the range
    while sfirst != slast {
        __move_backward_impl_call_Lambda::<__deque_iterator_fe89>::call_pair_Nestability_unique_ptr_Task_ptr(
            &raw const __func,
            __segmented_iterator_traits::<__deque_iterator_fe89>::__begin(slast),
            __segmented_iterator_traits::<__deque_iterator_fe89>::__end::<32>(slast),
        );
        slast = slast.sub(1);
    }
    // iterate over the first segment
    __move_backward_impl_call_Lambda::<__deque_iterator_fe89>::call_pair_Nestability_unique_ptr_Task_ptr(
        &raw const __func,
        __segmented_iterator_traits::<__deque_iterator_fe89>::__local(__first),
        __segmented_iterator_traits::<__deque_iterator_fe89>::__end::<32>(slast),
    );
}

#[inline]
pub unsafe fn __for_each_segment_backward_f52c(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __func: __move_backward_impl_call_Lambda<__deque_iterator_31f5>,
) {
    let sfirst = __segmented_iterator_traits::<__deque_iterator_31f5>::__segment(__first);
    let mut slast = __segmented_iterator_traits::<__deque_iterator_31f5>::__segment(__last);
    // We are in a single segment, so we might not be at the beginning or end
    if sfirst == slast {
        __move_backward_impl_call_Lambda::<__deque_iterator_31f5>::call(
            &raw const __func,
            __segmented_iterator_traits::<__deque_iterator_31f5>::__local(__first),
            __segmented_iterator_traits::<__deque_iterator_31f5>::__local(__last),
        );
        return;
    }
    // We have more than one segment. Iterate over the last segment, since we might not start at the end
    __move_backward_impl_call_Lambda::<__deque_iterator_31f5>::call(
        &raw const __func,
        __segmented_iterator_traits::<__deque_iterator_31f5>::__begin(slast),
        __segmented_iterator_traits::<__deque_iterator_31f5>::__local(__last),
    );
    slast = slast.sub(1);
    // iterate over the segments which are guaranteed to be completely in the range
    while sfirst != slast {
        __move_backward_impl_call_Lambda::<__deque_iterator_31f5>::call(
            &raw const __func,
            __segmented_iterator_traits::<__deque_iterator_31f5>::__begin(slast),
            __segmented_iterator_traits::<__deque_iterator_31f5>::__end::<64>(slast),
        );
        slast = slast.sub(1);
    }
    // iterate over the first segment
    __move_backward_impl_call_Lambda::<__deque_iterator_31f5>::call(
        &raw const __func,
        __segmented_iterator_traits::<__deque_iterator_31f5>::__local(__first),
        __segmented_iterator_traits::<__deque_iterator_31f5>::__end::<64>(slast),
    );
}
