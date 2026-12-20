//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::lib::__algorithm::copy_move_common::{
    __Cr___copy_move_unwrap_iters_T_T_T_89_07b7f, __Cr___copy_move_unwrap_iters_T_T_T_89_1440f,
    __Cr___copy_move_unwrap_iters_T_T_T_89_3411d, __Cr___copy_move_unwrap_iters_T_T_T_89_49a33,
    __Cr___copy_move_unwrap_iters_T_T_T_89_55073, __Cr___copy_move_unwrap_iters_T_T_T_89_6523d,
    __Cr___copy_move_unwrap_iters_T_T_T_89_99fcb, __Cr___copy_move_unwrap_iters_T_T_T_89_ab113,
    __Cr___copy_move_unwrap_iters_T_T_T_89_ac043, __Cr___copy_move_unwrap_iters_T_T_T_89_b46cf,
    __Cr___copy_move_unwrap_iters_T_T_T_89_c39e5, __Cr___copy_move_unwrap_iters_T_T_T_89_c7373,
    __Cr___copy_move_unwrap_iters_T_T_T_89_ea8d3, __Cr___copy_move_unwrap_iters_T_T_T_89_fd447,
    __Cr___copy_trivial_impl_T_T_T_58_29b79, __Cr___copy_trivial_impl_T_T_T_58_37219,
    __Cr___copy_trivial_impl_T_T_T_58_4ce41, __Cr___copy_trivial_impl_T_T_T_58_7ccb9,
    __Cr___copy_trivial_impl_T_T_T_58_85ca5, __Cr___copy_trivial_impl_T_T_T_58_c7911,
    __copy_move_unwrap_iters___copy_impl_7c5f, __copy_move_unwrap_iters___copy_impl_ec94,
};
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_5c8e, __in_out_result_const_string_ptr_string_ptr,
};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::ostreambuf_iterator::{__specialized_algorithm___copy_4c53, ostreambuf_iterator_i8};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector__ConstructTransaction};
use crate::lib::string::basic_string;
#[cfg(feature = "unittests")]
use crate::lib::__algorithm::copy_move_common::{
    __Cr___copy_move_unwrap_iters_T_T_T_89_a3135, __Cr___copy_move_unwrap_iters_T_T_T_89_c7ee1,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "v8")]
use crate::lib::__algorithm::copy_move_common::__Cr___copy_move_unwrap_iters_T_T_T_89_f106b;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_impl {
    pub _empty: u8,
}

impl __copy_impl {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_50_ca093<T: Copy>(
        self,
        mut __first: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __last: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        mut __result: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> __in_out_result<
        *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        while __first != __last {
            DictionaryEntry::<__Cr_vector_a38e9<T, allocator<T>>>::internal_op_assign_T_fefcd(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<
            *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        > {
            __in_: __first,
            __out_: __result,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_50_c9d31<T: Copy>(
        self,
        mut __first: *const T,
        __last: *const T,
        mut __result: back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> __in_out_result<*const T, back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>>
    where
        __Cr___split_buffer_03b59<T>: rt::Destroy,
    {
        while __first != __last {
            back_insert_iterator::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_op_assign_T_6d661(
                back_insert_iterator::<__Cr_vector_a38e9<T, allocator<T>>>::op_deref(&raw mut __result),
                *__first,
            );
            __first = __first.add(1);
        }
        __in_out_result::<*const T, back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_50_0d9b7<T: Copy, U: Copy>(
        self,
        mut __first: *const pair<T, U>,
        __last: *const pair<T, U>,
        mut __result: *mut pair<T, U>,
    ) -> __in_out_result<*const pair<T, U>, *mut pair<T, U>> {
        while __first != __last {
            pair::<T, U>::__Cr_op_assign_T_137b1(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const pair<T, U>, *mut pair<T, U>> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_string_ptr(
        self,
        mut __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
        mut __result: *mut basic_string<i8>,
    ) -> __in_out_result_const_string_ptr_string_ptr {
        while __first != __last {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_const_string_ptr_string_ptr { __in_: __first, __out_: __result }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_50_aced5<T: Copy>(
        self,
        mut __first: *mut T,
        __last: *mut T,
        mut __result: back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> __in_out_result<*mut T, back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>>
    where
        __Cr___split_buffer_03b59<T>: rt::Destroy,
    {
        while __first != __last {
            back_insert_iterator::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_op_assign_T_6d661(
                back_insert_iterator::<__Cr_vector_a38e9<T, allocator<T>>>::op_deref(&raw mut __result),
                *__first,
            );
            __first = __first.add(1);
        }
        __in_out_result::<*mut T, back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call(
        __first: *const i8,
        __last: *const i8,
        __result: ostreambuf_iterator_i8,
    ) -> __in_out_result<*const i8, ostreambuf_iterator_i8> {
        __specialized_algorithm___copy_4c53::call(__first, __last, __result)
    }

    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_115_5fc7b<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __Cr___copy_trivial_impl_T_T_T_58_37219::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_115_c2c5b<_In: Copy>(
        self,
        __first: *const _In,
        __last: *const _In,
        __result: *mut _In,
    ) -> __in_out_result<*const _In, *mut _In> {
        __Cr___copy_trivial_impl_T_T_T_58_29b79::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_115_46115<_In: Copy>(
        self,
        __first: *const _In,
        __last: *const _In,
        __result: *mut _In,
    ) -> __in_out_result<*const _In, *mut _In> {
        __Cr___copy_trivial_impl_T_T_T_58_7ccb9::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_115_8b465<_In: Copy, const N: usize>(
        self,
        __first: *const _In,
        __last: *const _In,
        __result: *mut _In,
    ) -> __in_out_result<*const _In, *mut _In> {
        __Cr___copy_trivial_impl_T_T_T_58_4ce41::<_In, N>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_115_34711<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __Cr___copy_trivial_impl_T_T_T_58_85ca5::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_115_f4c73<_In: Copy, const N: usize>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __Cr___copy_trivial_impl_T_T_T_58_c7911::<_In, N>(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_651b5<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_fd447::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_18303<T: Copy>(
    __first: *const T,
    __last: *const T,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_3411d::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_ea8e7<T: Copy>(
    __first: *const T,
    __last: *const T,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_b46cf::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i8_ptr_5038(
    __first: *const i8,
    __last: *const i8,
    __result: ostreambuf_iterator_i8,
) -> __in_out_result<*const i8, ostreambuf_iterator_i8> {
    __copy_move_unwrap_iters___copy_impl_7c5f(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i8_ptr_3fa1(
    __first: *const i8,
    __last: *const i8,
    __result: ostreambuf_iterator_i8,
) -> __in_out_result<*const i8, ostreambuf_iterator_i8> {
    __copy_move_unwrap_iters___copy_impl_ec94(__first, __last, __result)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_6ae17<T: Copy>(
    __first: *const T,
    __last: *const T,
    __result: back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>,
) -> __in_out_result<*const T, back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>>
where
    __Cr___split_buffer_03b59<T>: rt::Destroy,
{
    __Cr___copy_move_unwrap_iters_T_T_T_89_c7ee1::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_99031<T: Copy, const N: usize>(
    __first: *const T,
    __last: *const T,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_ac043::<T, N>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_79495<T: Copy>(
    __first: *const T,
    __last: *const T,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_6523d::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_54d8b<T: Copy, U: Copy>(
    __first: *const pair<T, U>,
    __last: *const pair<T, U>,
    __result: *mut pair<T, U>,
) -> __in_out_result<*const pair<T, U>, *mut pair<T, U>> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_ea8d3::<T, U>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_a923d<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_c39e5::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_e380f<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __result: *mut T,
) -> __in_out_result<__wrap_iter<*const T>, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_07b7f::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_1c141<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __result: __wrap_iter<*mut T>,
) -> __in_out_result<__wrap_iter<*const T>, __wrap_iter<*mut T>> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_1440f::<T>(__first, __last, __result)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_f1575<T: Copy>(
    __first: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    __last: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    __result: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> __in_out_result<
    __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    __Cr___copy_move_unwrap_iters_T_T_T_89_a3135::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_f8cc5<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __result: *mut T,
) -> __in_out_result<__wrap_iter<*const T>, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_c7373::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_692a3<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __result: __wrap_iter<*mut T>,
) -> __in_out_result<__wrap_iter<*const T>, __wrap_iter<*mut T>> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_99fcb::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_bf46f<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __result: *mut T,
) -> __in_out_result<__wrap_iter<*mut T>, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_ab113::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_8ebf7(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    __result: *mut u8,
) -> __in_out_result_5c8e {
    __Cr___copy_move_unwrap_iters_T_T_T_89_55073(__first, __last, __result)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_e2ef9<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __result: back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>,
) -> __in_out_result<__wrap_iter<*mut T>, back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>>
where
    __Cr___split_buffer_03b59<T>: rt::Destroy,
{
    __Cr___copy_move_unwrap_iters_T_T_T_89_f106b::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___copy_T_T_T_122_661c1<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_49a33::<T, N>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr_copy_T_T_T_128_abaf9<T: Copy>(__first: *const T, __last: *const T, __result: *mut T) -> *mut T {
    __Cr___copy_T_T_T_122_18303::<T>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_T_T_T_128_ab743<T: Copy>(__first: *const T, __last: *const T, __result: *mut T) -> *mut T {
    __Cr___copy_T_T_T_122_ea8e7::<T>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_i8_ptr_18dc(
    __first: *const i8,
    __last: *const i8,
    __result: ostreambuf_iterator_i8,
) -> ostreambuf_iterator_i8 {
    __copy_const_i8_ptr_5038(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_i8_ptr_af35(
    __first: *const i8,
    __last: *const i8,
    __result: ostreambuf_iterator_i8,
) -> ostreambuf_iterator_i8 {
    __copy_const_i8_ptr_3fa1(__first, __last, __result).__out_
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_copy_T_T_T_128_8d363<T: Copy>(
    __first: *const T,
    __last: *const T,
    __result: back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>,
) -> back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>
where
    __Cr___split_buffer_03b59<T>: rt::Destroy,
{
    __Cr___copy_T_T_T_122_6ae17::<T>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_T_T_T_128_a1e0f<T: Copy, const N: usize>(
    __first: *const T,
    __last: *const T,
    __result: *mut T,
) -> *mut T {
    __Cr___copy_T_T_T_122_99031::<T, N>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_T_T_T_128_2080f<T: Copy>(__first: *const T, __last: *const T, __result: *mut T) -> *mut T {
    __Cr___copy_T_T_T_122_79495::<T>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_T_T_T_128_8e2cf<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __Cr___copy_T_T_T_122_a923d::<T>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_T_T_T_128_8e529(__first: *mut u8, __last: *mut u8, __result: *mut u8) -> *mut u8 {
    __Cr___copy_T_T_T_122_651b5::<u8>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_T_T_T_128_e7d7b<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __result: *mut T,
) -> *mut T {
    __Cr___copy_T_T_T_122_e380f::<T>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_T_T_T_128_0edff<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __result: __wrap_iter<*mut T>,
) -> __wrap_iter<*mut T> {
    __Cr___copy_T_T_T_122_1c141::<T>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_T_T_T_128_0e451<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __result: __wrap_iter<*mut T>,
) -> __wrap_iter<*mut T> {
    __Cr___copy_T_T_T_122_692a3::<T>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_T_T_T_128_5be59<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> *mut T {
    __Cr___copy_T_T_T_122_661c1::<T, N>(__first, __last, __result).__out_
}
