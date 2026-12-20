//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move_backward.h

use crate::lib::__algorithm::copy_move_common::{
    __Cr___copy_backward_trivial_impl_T_T_T_68_235a9, __Cr___copy_backward_trivial_impl_T_T_T_68_26665,
    __Cr___copy_backward_trivial_impl_T_T_T_68_d3f51, __Cr___copy_move_unwrap_iters_T_T_T_89_775ff,
    __Cr___copy_move_unwrap_iters_T_T_T_89_b7e09, __Cr___copy_move_unwrap_iters_T_T_T_89_bde57,
    __Cr___copy_move_unwrap_iters_T_T_T_89_d4abf, __Cr___copy_move_unwrap_iters_T_T_T_89_f7f7f,
};
use crate::lib::__algorithm::in_out_result::__in_out_result;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
#[cfg(feature = "unittests")]
use crate::lib::__algorithm::copy_move_common::__Cr___copy_move_unwrap_iters_T_T_T_89_fa99d;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_backward_impl__ClassicAlgPolicy {
    pub _empty: u8,
}

impl __move_backward_impl__ClassicAlgPolicy {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<T: Copy>(
        self,
        __first: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __last: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        mut __result: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> __in_out_result<
        *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    > {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(
            __first, __last,
        );
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >(last_iter);
            __result = __result.sub(1);
            DictionaryEntry::<__Cr_vector_a38e9<T, allocator<T>>>::internal_op_assign_T_03acb(__result, a_1);
        }
        __in_out_result::<
            *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        > {
            __in_: original_last_iter,
            __out_: __result,
        }
    }

    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_110_fe953<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __Cr___copy_backward_trivial_impl_T_T_T_68_d3f51::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_110_df1bf<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __Cr___copy_backward_trivial_impl_T_T_T_68_26665::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_110_939ed<_In: Copy, const N: usize>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __Cr___copy_backward_trivial_impl_T_T_T_68_235a9::<_In, N>(__first, __last, __result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_backward_impl_call_Lambda<_InIter> {
    pub __result: *mut _InIter,
}

#[inline]
pub unsafe fn __Cr___move_backward_T_T_T_117_78beb<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_d4abf::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_backward_T_T_T_117_a30bb<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_bde57::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_backward_T_T_T_117_5a18b<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_b7e09::<T>(__first, __last, __result)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___move_backward_T_T_T_117_96cb1<T: Copy>(
    __first: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __last: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __result: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> __in_out_result<
    *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_fa99d::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_backward_T_T_T_117_3e4a9<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_775ff::<T, N>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_backward_T_T_T_117_6f745<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __result: __wrap_iter<*mut T>,
) -> __in_out_result<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_f7f7f::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr_move_backward_T_T_T_128_95c83<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __Cr___move_backward_T_T_T_117_78beb::<T>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_move_backward_T_T_T_128_c8c41<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __Cr___move_backward_T_T_T_117_5a18b::<T>(__first, __last, __result).__out_
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_move_backward_T_T_T_128_7798d<T: Copy>(
    __first: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __last: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __result: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>> {
    __Cr___move_backward_T_T_T_117_96cb1::<T>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_move_backward_T_T_T_128_cd9cb(__first: *mut u8, __last: *mut u8, __result: *mut u8) -> *mut u8 {
    __Cr___move_backward_T_T_T_117_a30bb::<u8>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_move_backward_T_T_T_128_1c0af<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> *mut T {
    __Cr___move_backward_T_T_T_117_3e4a9::<T, N>(__first, __last, __result).__out_
}
