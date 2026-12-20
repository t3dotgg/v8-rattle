//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::lib::__algorithm::copy::{
    __Cr___copy_T_T_T_122_18303, __Cr___copy_T_T_T_122_54d8b, __Cr___copy_T_T_T_122_651b5, __Cr___copy_T_T_T_122_79495,
    __Cr___copy_T_T_T_122_8ebf7, __Cr___copy_T_T_T_122_99031, __Cr___copy_T_T_T_122_a923d, __Cr___copy_T_T_T_122_bf46f,
    __Cr___copy_T_T_T_122_e380f, __Cr___copy_T_T_T_122_ea8e7, __Cr___copy_T_T_T_122_f8cc5,
};
use crate::lib::__algorithm::in_out_result::{__in_out_result, __in_out_result_5c8e};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector__ConstructTransaction};
#[cfg(feature = "unittests")]
use crate::lib::__algorithm::copy::__Cr___copy_T_T_T_122_f1575;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

#[inline]
pub unsafe fn __Cr___copy_n_T_isize_T_35_9d6fd<T: Copy>(
    __first: *mut T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*mut T, *mut T> { __in_: __first, __out_: __result };
    }
    __Cr___copy_T_T_T_122_651b5::<T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __Cr___copy_n_T_isize_T_35_a3d21<T: Copy>(
    __first: *const T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in_: __first, __out_: __result };
    }
    __Cr___copy_T_T_T_122_ea8e7::<T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __Cr___copy_n_T_isize_T_35_a363f<T: Copy>(
    __first: *const T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in_: __first, __out_: __result };
    }
    __Cr___copy_T_T_T_122_18303::<T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __Cr___copy_n_T_isize_T_35_add29<T: Copy, const N: usize>(
    __first: *const T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in_: __first, __out_: __result };
    }
    __Cr___copy_T_T_T_122_99031::<T, N>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __Cr___copy_n_T_isize_T_35_40b45<T: Copy, U: Copy>(
    __first: *const pair<T, U>,
    __n: isize,
    __result: *mut pair<T, U>,
) -> __in_out_result<*const pair<T, U>, *mut pair<T, U>> {
    if __n <= 0 {
        return __in_out_result::<*const pair<T, U>, *mut pair<T, U>> { __in_: __first, __out_: __result };
    }
    __Cr___copy_T_T_T_122_54d8b::<T, U>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __Cr___copy_n_T_isize_T_35_d0743<T: Copy>(
    __first: *const T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in_: __first, __out_: __result };
    }
    __Cr___copy_T_T_T_122_79495::<T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __Cr___copy_n_T_isize_T_35_9bd7d<T: Copy>(
    __first: *mut T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*mut T, *mut T> { __in_: __first, __out_: __result };
    }
    __Cr___copy_T_T_T_122_a923d::<T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __Cr___copy_n_T_isize_T_35_0f65d<T: Copy>(
    __first: __wrap_iter<*const T>,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<__wrap_iter<*const T>, *mut T> {
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<*const T>, *mut T> { __in_: __first, __out_: __result };
    }
    __Cr___copy_T_T_T_122_e380f::<T>(__first, __first.__Cr_op_add_isize_const_3e81d(__n), __result)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___copy_n_T_isize_T_35_ee383<T: Copy>(
    __first: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    __n: isize,
    __result: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> __in_out_result<
    __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    if __n <= 0 {
        return __in_out_result::<
            __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        > {
            __in_: __first,
            __out_: __result,
        };
    }
    __Cr___copy_T_T_T_122_f1575::<T>(__first, __first.__Cr_op_add_isize_const_3e81d(__n), __result)
}

#[inline]
pub unsafe fn __Cr___copy_n_T_isize_T_35_39715<T: Copy>(
    __first: __wrap_iter<*const T>,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<__wrap_iter<*const T>, *mut T> {
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<*const T>, *mut T> { __in_: __first, __out_: __result };
    }
    __Cr___copy_T_T_T_122_f8cc5::<T>(__first, __first.__Cr_op_add_isize_const_3e81d(__n), __result)
}

#[inline]
pub unsafe fn __Cr___copy_n_T_isize_T_35_135c9<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<__wrap_iter<*mut T>, *mut T> {
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<*mut T>, *mut T> { __in_: __first, __out_: __result };
    }
    __Cr___copy_T_T_T_122_bf46f::<T>(__first, __first.__Cr_op_add_isize_const_972f5(__n), __result)
}

#[inline]
pub unsafe fn __Cr___copy_n_T_isize_T_35_7baa3(
    __first: __wrap_iter<*mut u8>,
    __n: isize,
    __result: *mut u8,
) -> __in_out_result_5c8e {
    if __n <= 0 {
        return __in_out_result_5c8e { __in_: __first, __out_: __result };
    }
    __Cr___copy_T_T_T_122_8ebf7(__first, __first.__Cr_op_add_isize_const_972f5(__n), __result)
}

#[inline]
pub unsafe fn __Cr_copy_n_T_usize_T_85_fb7cf<T: Copy>(__first: *const T, __n: usize, __result: *mut T) -> *mut T {
    let converted = __n;
    __Cr___copy_n_T_isize_T_35_a3d21::<T>(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_n_T_usize_T_85_46153<T: Copy>(__first: *const T, __n: usize, __result: *mut T) -> *mut T {
    let converted = __n;
    __Cr___copy_n_T_isize_T_35_a363f::<T>(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n<T: Copy>(__first: *mut T, __n: i32, __result: *mut T) -> *mut T {
    let converted = __n;
    __Cr___copy_n_T_isize_T_35_9bd7d::<T>(__first, converted as isize, __result).__out_
}
