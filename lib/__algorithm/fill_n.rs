//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill_n.h

use crate::lib::__hash_table::{__hash_node, __hash_node_base};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::opaque::__single_iterator;
#[cfg(feature = "v8")]
use crate::lib::__bit_reference::{__Cr___specialized_algorithm_ab251, __bit_iterator};
#[cfg(feature = "v8")]
use crate::src::objects::slots::{SlotBase, UnalignedSlot, UnalignedSlot_Reference};

// fill_n isn't specialized for std::memset, because the compiler already optimizes the loop to a call to std::memset.

#[inline]
pub unsafe fn __Cr___fill_n_T_isize_T_39_d75cd<_Tp: Copy>(
    mut __first: *mut _Tp,
    mut __n: isize,
    __value: *const _Tp,
) -> *mut _Tp {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_T_usize_T_39<_Tp: Copy>(mut __first: *mut _Tp, mut __n: usize, __value: *const _Tp) -> *mut _Tp {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___fill_n_T_i32_T_39_4a989<_Tp: Copy>(
    mut __first: *mut _Tp,
    mut __n: i32,
    __value: *const _Tp,
) -> *mut _Tp {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_T_usize_mutrtcvoid_ref_39<T: Copy, U: Copy>(
    mut __first: *mut *mut __hash_node_base<*mut __hash_node<T, U>>,
    mut __n: usize,
    __value: *const *mut rt::c_void,
) -> *mut *mut __hash_node_base<*mut __hash_node<T, U>> {
    while __n > 0 {
        *__first = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<T, U>>>();
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr___fill_n_T_isize_T_39_69c9f<_Tp: Copy>(
    mut __first: __wrap_iter<*mut _Tp>,
    mut __n: isize,
    __value: *const _Tp,
) -> __wrap_iter<*mut _Tp> {
    while __n > 0 {
        *__first.op_deref() = *__value;
        __wrap_iter::<*mut _Tp>::__Cr_op_inc_0be8d(&raw mut __first);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___fill_n_T_i32_T_39_6e8cf<_Tp: Copy, const N: usize>(
    mut __first: UnalignedSlot<_Tp>,
    mut __n: i32,
    __value: *const _Tp,
) -> UnalignedSlot<_Tp> {
    while __n > 0 {
        UnalignedSlot_Reference::<_Tp>::op_assign(&mut __first.op_deref(), *__value);
        SlotBase::<UnalignedSlot<_Tp>, _Tp, 1>::op_inc::<N>(
            &raw mut __first as *mut SlotBase<UnalignedSlot<_Tp>, _Tp, 1>,
        );
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __fill_n_T_usize_bool_ref_60<T: Copy>(
    __first: __bit_iterator<T, false, *mut usize>,
    __n: usize,
    __value: *const bool,
) -> __bit_iterator<T, false, *mut usize> {
    __Cr___specialized_algorithm_ab251::<__single_iterator<__bit_iterator<T, false, *mut usize>>>::call(
        __first, __n, __value,
    )
}

#[inline]
pub unsafe fn fill_n_T_usize_T_67<_Tp: Copy>(__first: *mut _Tp, __n: usize, __value: *const _Tp) -> *mut _Tp {
    __fill_n_T_usize_T_39::<_Tp>(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n<_Tp: Copy>(__first: *mut _Tp, __n: i32, __value: *const _Tp) -> *mut _Tp {
    __Cr___fill_n_T_i32_T_39_4a989::<_Tp>(__first, __n, __value)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn fill_n_T_usize_bool_ref_67<T: Copy>(
    __first: __bit_iterator<T, false, *mut usize>,
    __n: usize,
    __value: *const bool,
) -> __bit_iterator<T, false, *mut usize> {
    __fill_n_T_usize_bool_ref_60::<T>(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_T_usize_mutrtcvoid_ref_67<T: Copy, U: Copy>(
    __first: *mut *mut __hash_node_base<*mut __hash_node<T, U>>,
    __n: usize,
    __value: *const *mut rt::c_void,
) -> *mut *mut __hash_node_base<*mut __hash_node<T, U>> {
    __fill_n_T_usize_mutrtcvoid_ref_39::<T, U>(__first, __n, __value)
}
