// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/advance.h

use crate::lib::__iterator::iterator_traits::{bidirectional_iterator_tag, random_access_iterator_tag};
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__tree::__tree_const_iterator;
use crate::lib::list::__list_iterator;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_WriteIterator;

#[inline]
pub unsafe fn __Cr___advance_T_isize_bidirectional_iterator_tag_46_7d30d<T: Copy>(
    __i: *mut __list_iterator<T>,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator::<T>::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator::<T>::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __Cr___advance_T_isize_bidirectional_iterator_tag_46_a219b<T: Copy, U: Copy>(
    __i: *mut __tree_const_iterator<T, *mut U>,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator::<T, *mut U>::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator::<T, *mut U>::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __advance_WriteIterator_ref<T: Copy, const N: usize>(
    __i: *mut SegmentedTable_WriteIterator<T, N>,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            SegmentedTable_WriteIterator::<T, N>::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            SegmentedTable_WriteIterator::<T, N>::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __Cr___advance_T_isize_random_access_iterator_tag_57_4316f<T: Copy>(
    __i: *mut *mut T,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __Cr___advance_T_isize_random_access_iterator_tag_57_23e2d<T: Copy>(
    __i: *mut *const T,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __Cr___advance_T_isize_random_access_iterator_tag_57_92689<T: Copy>(
    __i: *mut __wrap_iter<*mut T>,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter::<*mut T>::__Cr_op_add_assign_isize_e160d(__i, __n);
}

#[inline]
pub unsafe fn __Cr___advance_T_isize_random_access_iterator_tag_57_63787<T: Copy>(
    __i: *mut __wrap_iter<*const T>,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter::<*const T>::__Cr_op_add_assign_isize_3d393(__i, __n);
}

#[inline]
pub unsafe fn __Cr___advance_T_isize_random_access_iterator_tag_57_ec355<T: Copy>(
    __i: *mut move_iterator<__wrap_iter<*mut T>>,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    move_iterator::<__wrap_iter<*mut T>>::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __Cr_advance_T_isize_65_2bbe3<T: Copy>(__i: *mut *mut T, __orig_n: isize) {
    let n = __orig_n;
    __Cr___advance_T_isize_random_access_iterator_tag_57_4316f::<T>(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __Cr_advance_T_isize_65_16805<T: Copy>(__i: *mut *const T, __orig_n: isize) {
    let n = __orig_n;
    __Cr___advance_T_isize_random_access_iterator_tag_57_23e2d::<T>(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __Cr_advance_T_isize_65_38d07<T: Copy>(__i: *mut __list_iterator<T>, __orig_n: isize) {
    let n = __orig_n;
    __Cr___advance_T_isize_bidirectional_iterator_tag_46_7d30d::<T>(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn __Cr_advance_T_isize_65_f86cd<T: Copy, U: Copy>(
    __i: *mut __tree_const_iterator<T, *mut U>,
    __orig_n: isize,
) {
    let n = __orig_n;
    __Cr___advance_T_isize_bidirectional_iterator_tag_46_a219b::<T, U>(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn __Cr_advance_T_isize_65_85423<T: Copy>(__i: *mut __wrap_iter<*mut T>, __orig_n: isize) {
    let n = __orig_n;
    __Cr___advance_T_isize_random_access_iterator_tag_57_92689::<T>(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __Cr_advance_T_isize_65_9d151<T: Copy>(__i: *mut __wrap_iter<*const T>, __orig_n: isize) {
    let n = __orig_n;
    __Cr___advance_T_isize_random_access_iterator_tag_57_63787::<T>(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __Cr_advance_T_isize_65_aa61f<T: Copy>(__i: *mut move_iterator<__wrap_iter<*mut T>>, __orig_n: isize) {
    let n = __orig_n;
    __Cr___advance_T_isize_random_access_iterator_tag_57_ec355::<T>(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn advance_WriteIterator_ref<T: Copy, const N: usize>(
    __i: *mut SegmentedTable_WriteIterator<T, N>,
    __orig_n: isize,
) {
    let n = __orig_n;
    __advance_WriteIterator_ref::<T, N>(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

// [range.iter.op.advance]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___advance {
    pub _empty: u8,
}

impl ranges___advance {
    /// Preconditions: Either `assignable_from<I&, S> || sized_sentinel_for<S, I>` is modeled, or [i, bound_sentinel)
    /// denotes a range.
    #[inline]
    pub unsafe fn call<T: Copy>(self, __i: *mut *mut T, __bound_sentinel: *mut T) {
        // If `I` and `S` model `assignable_from<I&, S>`, equivalent to `i = std::move(bound_sentinel)`.
        // Otherwise, if `S` and `I` model `sized_sentinel_for<S, I>`, equivalent to `ranges::advance(i, bound_sentinel -
        // i)`.
        *__i = __bound_sentinel;
    }
}

pub const __cpo_advance: ranges___advance = ranges___advance { _empty: 0 };
