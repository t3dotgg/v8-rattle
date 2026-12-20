//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::{__in_out_result, __in_out_result_5c8e};
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_2e6a1, __Cr___rewrap_iter_T_T_75_3dc93, __Cr___rewrap_iter_T_T_75_b84a3,
    __Cr___unwrap_iter_T_62_4b333, __Cr___unwrap_iter_T_62_5a597, __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___rewrap_range_T_T_46_1c8f7, __Cr___rewrap_range_T_T_46_45445, __Cr___rewrap_range_T_T_46_4586f,
    __Cr___rewrap_range_T_T_46_6ca5d, __Cr___rewrap_range_T_T_46_974fb, __Cr___unwrap_range_T_T_35_4158b,
    __Cr___unwrap_range_T_T_35_8a49b, __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::ostreambuf_iterator::ostreambuf_iterator_i8;
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__string::constexpr_c_functions::{
    __Cr___constexpr_memmove_T_T___element_count_207_01237, __Cr___constexpr_memmove_T_T___element_count_207_60101,
    __Cr___constexpr_memmove_T_T___element_count_207_c0f4d, __Cr___constexpr_memmove_T_T___element_count_207_c1d37,
    __Cr___constexpr_memmove_T_T___element_count_207_c4d19, __Cr___constexpr_memmove_T_T___element_count_207_d54c1,
};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector__ConstructTransaction};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "v8")]
use crate::lib::__algorithm::copy_backward::__copy_backward_impl__ClassicAlgPolicy;

// `memmove` algorithms implementation.

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_T_T_T_58_85ca5<_In: Copy>(
    __first: *mut _In,
    __last: *mut _In,
    __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_T_T___element_count_207_d54c1::<_In>(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_T_T_T_58_37219<_In: Copy>(
    __first: *mut _In,
    __last: *mut _In,
    __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_T_T___element_count_207_c4d19::<_In>(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_T_T_T_58_29b79<_In: Copy>(
    __first: *const _In,
    __last: *const _In,
    __result: *mut _In,
) -> __in_out_result<*const _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_T_T___element_count_207_60101::<_In>(__result, __first, n);
    __in_out_result::<*const _In, *mut _In> { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_T_T_T_58_7ccb9<_In: Copy>(
    __first: *const _In,
    __last: *const _In,
    __result: *mut _In,
) -> __in_out_result<*const _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_T_T___element_count_207_c0f4d::<_In>(__result, __first, n);
    __in_out_result::<*const _In, *mut _In> { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_T_T_T_58_4ce41<_In: Copy, const N: usize>(
    __first: *const _In,
    __last: *const _In,
    __result: *mut _In,
) -> __in_out_result<*const _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_T_T___element_count_207_c1d37::<_In, N>(__result, __first, n);
    __in_out_result::<*const _In, *mut _In> { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_T_T_T_58_c7911<_In: Copy, const N: usize>(
    __first: *mut _In,
    __last: *mut _In,
    __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_T_T___element_count_207_01237::<_In, N>(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_backward_trivial_impl_T_T_T_68_d3f51<_In: Copy>(
    __first: *mut _In,
    __last: *mut _In,
    mut __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __Cr___constexpr_memmove_T_T___element_count_207_d54c1::<_In>(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __Cr___copy_backward_trivial_impl_T_T_T_68_26665<_In: Copy>(
    __first: *mut _In,
    __last: *mut _In,
    mut __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __Cr___constexpr_memmove_T_T___element_count_207_c4d19::<_In>(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __Cr___copy_backward_trivial_impl_T_T_T_68_235a9<_In: Copy, const N: usize>(
    __first: *mut _In,
    __last: *mut _In,
    mut __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __Cr___constexpr_memmove_T_T___element_count_207_01237::<_In, N>(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in_: __last, __out_: __result }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_93eaf<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result = rt::zeroed!(__copy_backward_impl__ClassicAlgPolicy).call::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_fd447<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_5fc7b::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_3411d<T: Copy>(
    __first: *const T,
    __last: *const T,
    __out_first: *mut T,
) -> __in_out_result<*const T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_c2c5b::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*const T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_b46cf<T: Copy>(
    __first: *const T,
    __last: *const T,
    __out_first: *mut T,
) -> __in_out_result<*const T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_46115::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*const T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7c5f(
    __first: *const i8,
    __last: *const i8,
    __out_first: ostreambuf_iterator_i8,
) -> __in_out_result<*const i8, ostreambuf_iterator_i8> {
    let range: pair<*const i8, *const i8> = __Cr___unwrap_range_T_T_35_8c377::<*const i8>(__first, __last);
    let result: __in_out_result<*const i8, ostreambuf_iterator_i8> = __copy_impl::call(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<ostreambuf_iterator_i8>(__out_first),
    );
    __in_out_result::<*const i8, ostreambuf_iterator_i8> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<i8>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<ostreambuf_iterator_i8>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ec94(
    __first: *const i8,
    __last: *const i8,
    __out_first: ostreambuf_iterator_i8,
) -> __in_out_result<*const i8, ostreambuf_iterator_i8> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const i8>(__first, __last);
    let result = __copy_impl::call(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<ostreambuf_iterator_i8>(__out_first),
    );
    __in_out_result::<*const i8, ostreambuf_iterator_i8> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<i8>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<ostreambuf_iterator_i8>(__out_first, result.__out_),
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_c7ee1<T: Copy>(
    __first: *const T,
    __last: *const T,
    __out_first: back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>,
) -> __in_out_result<*const T, back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>>
where
    __Cr___split_buffer_03b59<T>: rt::Destroy,
{
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_50_c9d31::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>>(__out_first),
    );
    __in_out_result::<*const T, back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>>(
            __out_first,
            result.__out_,
        ),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_ac043<T: Copy, const N: usize>(
    __first: *const T,
    __last: *const T,
    __out_first: *mut T,
) -> __in_out_result<*const T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_8b465::<T, N>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*const T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_6523d<T: Copy>(
    __first: *const T,
    __last: *const T,
    __out_first: *mut T,
) -> __in_out_result<*const T, *mut T> {
    let range: pair<*const T, *const T> = __Cr___unwrap_range_T_T_35_8c377::<*const T>(__first, __last);
    let result: __in_out_result<*const T, *mut T> = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_c2c5b::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*const T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_ea8d3<T: Copy, U: Copy>(
    __first: *const pair<T, U>,
    __last: *const pair<T, U>,
    __out_first: *mut pair<T, U>,
) -> __in_out_result<*const pair<T, U>, *mut pair<T, U>> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const pair<T, U>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_50_0d9b7::<T, U>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair<T, U>>(__out_first),
    );
    __in_out_result::<*const pair<T, U>, *mut pair<T, U>> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<pair<T, U>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<pair<T, U>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_c39e5<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_34711::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_07b7f<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __out_first: *mut T,
) -> __in_out_result<__wrap_iter<*const T>, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*const T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_46115::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<__wrap_iter<*const T>, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_1440f<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __out_first: __wrap_iter<*mut T>,
) -> __in_out_result<__wrap_iter<*const T>, __wrap_iter<*mut T>> {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*const T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_46115::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_94129::<*mut T>(__out_first),
    );
    __in_out_result::<__wrap_iter<*const T>, __wrap_iter<*mut T>> {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_b84a3::<T>(__out_first, result.__out_),
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_a3135<T: Copy>(
    __first: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    __last: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    __out_first: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> __in_out_result<
    __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    let range =
        __Cr___unwrap_range_T_T_35_4158b::<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_50_ca093::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__out_first),
    );
    __in_out_result::<
        __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    > {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(
            __first,
            result.__in_,
        ),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(
            __out_first,
            result.__out_,
        ),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_c7373<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __out_first: *mut T,
) -> __in_out_result<__wrap_iter<*const T>, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*const T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_c2c5b::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<__wrap_iter<*const T>, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_99fcb<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __out_first: __wrap_iter<*mut T>,
) -> __in_out_result<__wrap_iter<*const T>, __wrap_iter<*mut T>> {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*const T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_c2c5b::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_94129::<*mut T>(__out_first),
    );
    __in_out_result::<__wrap_iter<*const T>, __wrap_iter<*mut T>> {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_b84a3::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_ab113<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __out_first: *mut T,
) -> __in_out_result<__wrap_iter<*mut T>, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_34711::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<__wrap_iter<*mut T>, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_55073(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    __out_first: *mut u8,
) -> __in_out_result_5c8e {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut u8>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_5fc7b::<u8>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut u8>(__out_first),
    );
    __in_out_result_5c8e {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<u8>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<u8>(__out_first, result.__out_),
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_f106b<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __out_first: back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>,
) -> __in_out_result<__wrap_iter<*mut T>, back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>>
where
    __Cr___split_buffer_03b59<T>: rt::Destroy,
{
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_50_aced5::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>>(__out_first),
    );
    __in_out_result::<__wrap_iter<*mut T>, back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>> {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>>(
            __out_first,
            result.__out_,
        ),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_49a33<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_f4c73::<T, N>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_d4abf<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_110_fe953::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_bde57<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_110_df1bf::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_b7e09<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range: pair<*mut T, *mut T> = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result: __in_out_result<*mut T, *mut T> = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_T_T_T_const_110_fe953::<T>(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
        );
    __in_out_result::<*mut T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_fa99d<T: Copy>(
    __first: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __last: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __out_first: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> __in_out_result<
    *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
> {
    let range =
        __Cr___unwrap_range_T_T_35_8c377::<*mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__out_first),
    );
    __in_out_result::<
        *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    > {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(
            __first,
            result.__in_,
        ),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(
            __out_first,
            result.__out_,
        ),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_775ff<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_110_939ed::<T, N>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_f7f7f<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __out_first: __wrap_iter<*mut T>,
) -> __in_out_result<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_110_fe953::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_94129::<*mut T>(__out_first),
    );
    __in_out_result::<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_b84a3::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_77ca3<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_104_c9459::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_d9811<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_104_2b517::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_a2045<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range: pair<*mut T, *mut T> = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result: __in_out_result<*mut T, *mut T> = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_T_T_T_const_104_c9459::<T>(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
        );
    __in_out_result::<*mut T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_d75e9<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_104_806af::<T, N>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_3cc43<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __out_first: __wrap_iter<*mut T>,
) -> __in_out_result<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_104_c9459::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_94129::<*mut T>(__out_first),
    );
    __in_out_result::<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_b84a3::<T>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_c25b3<T: Copy, U: Copy>(
    __first: *mut pair<T, U>,
    __last: *mut pair<T, U>,
    __out_first: *mut pair<T, U>,
) -> __in_out_result<*mut pair<T, U>, *mut pair<T, U>> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut pair<T, U>>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_44_e83f5::<T, U>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair<T, U>>(__out_first),
    );
    __in_out_result::<*mut pair<T, U>, *mut pair<T, U>> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<pair<T, U>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<pair<T, U>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_8ae7d<T: Copy, U: Copy>(
    __first: *mut pair<T, U>,
    __last: *mut pair<T, U>,
    __out_first: __wrap_iter<*mut pair<T, U>>,
) -> __in_out_result<*mut pair<T, U>, __wrap_iter<*mut pair<T, U>>> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut pair<T, U>>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_44_e83f5::<T, U>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_94129::<*mut pair<T, U>>(__out_first),
    );
    __in_out_result::<*mut pair<T, U>, __wrap_iter<*mut pair<T, U>>> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<pair<T, U>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_b84a3::<pair<T, U>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_90d19<T: Copy, U: Copy>(
    __first: reverse_iterator<*mut pair<T, U>>,
    __last: reverse_iterator<*mut pair<T, U>>,
    __out_first: reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
) -> __in_out_result<reverse_iterator<*mut pair<T, U>>, reverse_iterator<__wrap_iter<*mut pair<T, U>>>> {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<reverse_iterator<*mut pair<T, U>>>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_44_d13d5::<T, U>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<reverse_iterator<__wrap_iter<*mut pair<T, U>>>>(__out_first),
    );
    __in_out_result::<reverse_iterator<*mut pair<T, U>>, reverse_iterator<__wrap_iter<*mut pair<T, U>>>> {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<reverse_iterator<*mut pair<T, U>>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<reverse_iterator<__wrap_iter<*mut pair<T, U>>>>(
            __out_first,
            result.__out_,
        ),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_e15df<T: Copy>(
    __first: reverse_iterator<*mut T>,
    __last: reverse_iterator<*mut T>,
    __out_first: reverse_iterator<__wrap_iter<*mut T>>,
) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<__wrap_iter<*mut T>>> {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<reverse_iterator<*mut T>>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_44_9d769::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<reverse_iterator<__wrap_iter<*mut T>>>(__out_first),
    );
    __in_out_result::<reverse_iterator<*mut T>, reverse_iterator<__wrap_iter<*mut T>>> {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<reverse_iterator<*mut T>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<reverse_iterator<__wrap_iter<*mut T>>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_ed5ab<T: Copy>(
    __first: reverse_iterator<*mut T>,
    __last: reverse_iterator<*mut T>,
    __out_first: reverse_iterator<*mut T>,
) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<*mut T>> {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<reverse_iterator<*mut T>>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_44_7b441::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<reverse_iterator<*mut T>>(__out_first),
    );
    __in_out_result::<reverse_iterator<*mut T>, reverse_iterator<*mut T>> {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<reverse_iterator<*mut T>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<reverse_iterator<*mut T>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __Cr___copy_move_unwrap_iters_T_T_T_89_eb4bb<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: __wrap_iter<*mut T>,
) -> __in_out_result<*mut T, __wrap_iter<*mut T>> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_104_c9459::<T>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_94129::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, __wrap_iter<*mut T>> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<T>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_b84a3::<T>(__out_first, result.__out_),
    }
}
