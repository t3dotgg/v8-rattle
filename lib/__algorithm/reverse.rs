//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/reverse.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185,
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6,
};
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__iterator::wrap_iter::{__Cr_op_cmp_T_T_200_76589, __Cr_op_eq_T_T_bc68b, __wrap_iter};
#[cfg(feature = "v8")]
use crate::src::objects::slots::{SlotBase, UnalignedSlot};

#[inline]
pub unsafe fn __Cr___reverse_impl_T_T_random_access_iterator_tag_40_abc95<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<T>(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __Cr___reverse_impl_T_T_random_access_iterator_tag_40_8831d<T: Copy>(
    mut __first: __wrap_iter<*mut *const T>,
    mut __last: __wrap_iter<*mut *const T>,
    p3: random_access_iterator_tag,
) {
    if !__Cr_op_eq_T_T_bc68b::<*const T>(__first, __last) {
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(
            {
                let p_2 = __wrap_iter::<*mut *const T>::__Cr_op_dec_62b7f(&raw mut __last)
                    as *const __wrap_iter<*mut *const T>;
                __Cr_op_cmp_T_T_200_76589::<*const T>(__first, *p_2)
            },
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<*const T>(__first, __last);
            __wrap_iter::<*mut *const T>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __Cr___reverse_impl_T_T_random_access_iterator_tag_40_858d5<T: Copy>(
    mut __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    p3: random_access_iterator_tag,
) {
    if !__Cr_op_eq_T_T_bc68b::<T>(__first, __last) {
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            {
                let p_2 = __wrap_iter::<*mut T>::__Cr_op_dec_62b7f(&raw mut __last) as *const __wrap_iter<*mut T>;
                __Cr_op_cmp_T_T_200_76589::<T>(__first, *p_2)
            },
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<T>(__first, __last);
            __wrap_iter::<*mut T>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___reverse_impl_T_T_random_access_iterator_tag_40_d8d07<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    p3: random_access_iterator_tag,
) {
    if __first.base.op_ne(__last.base) {
        while {
            let a_1 = (*SlotBase::<UnalignedSlot<T>, T, 1>::op_dec::<N>(
                &raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>,
            ))
            .base;
            __first.base.op_lt(a_1)
        } {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<T>(__first, __last);
            SlotBase::<UnalignedSlot<T>, T, 1>::op_inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>);
        }
    }
}

#[inline]
pub unsafe fn __Cr___reverse_T_T_47_37eb9<T: Copy>(__first: *mut T, __last: *mut T) {
    __Cr___reverse_impl_T_T_random_access_iterator_tag_40_abc95::<T>(
        __first,
        __last,
        rt::zeroed!(random_access_iterator_tag),
    );
}

#[inline]
pub unsafe fn __Cr___reverse_T_T_47_51b17<T: Copy>(
    __first: __wrap_iter<*mut *const T>,
    __last: __wrap_iter<*mut *const T>,
) {
    __Cr___reverse_impl_T_T_random_access_iterator_tag_40_8831d::<T>(
        __first,
        __last,
        rt::zeroed!(random_access_iterator_tag),
    );
}

#[inline]
pub unsafe fn __Cr___reverse_T_T_47_92a7b<T: Copy>(__first: __wrap_iter<*mut T>, __last: __wrap_iter<*mut T>) {
    __Cr___reverse_impl_T_T_random_access_iterator_tag_40_858d5::<T>(
        __first,
        __last,
        rt::zeroed!(random_access_iterator_tag),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___reverse_T_T_47_cffb9<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
) {
    __Cr___reverse_impl_T_T_random_access_iterator_tag_40_d8d07::<T, N>(
        __first,
        __last,
        rt::zeroed!(random_access_iterator_tag),
    );
}

#[inline]
pub unsafe fn __Cr_reverse_T_T_54_e3b37<T: Copy>(__first: *mut T, __last: *mut T) {
    __Cr___reverse_T_T_47_37eb9::<T>(__first, __last);
}

#[inline]
pub unsafe fn __Cr_reverse_T_T_54_dcdc1<T: Copy>(
    __first: __wrap_iter<*mut *const T>,
    __last: __wrap_iter<*mut *const T>,
) {
    __Cr___reverse_T_T_47_51b17::<T>(__first, __last);
}

#[inline]
pub unsafe fn __Cr_reverse_T_T_54_97efd<T: Copy>(__first: __wrap_iter<*mut T>, __last: __wrap_iter<*mut T>) {
    __Cr___reverse_T_T_47_92a7b::<T>(__first, __last);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_reverse_T_T_54_b7391<T: Copy, const N: usize>(__first: UnalignedSlot<T>, __last: UnalignedSlot<T>) {
    __Cr___reverse_T_T_47_cffb9::<T, N>(__first, __last);
}
