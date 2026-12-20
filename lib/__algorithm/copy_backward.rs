//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_backward.h

use crate::lib::__algorithm::copy_move_common::{
    __Cr___copy_backward_trivial_impl_T_T_T_68_d3f51, __Cr___copy_move_unwrap_iters_T_T_T_89_93eaf,
};
use crate::lib::__algorithm::in_out_result::__in_out_result;
use crate::src::copies::lib::__algorithm::copy_move_common::{
    __copy_backward_trivial_impl_const_usize_usize, __copy_move_unwrap_iters_4ca6,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_backward_impl__ClassicAlgPolicy {
    pub _empty: u8,
}

impl __copy_backward_impl__ClassicAlgPolicy {
    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_const_usize_usize_0(
        self,
        __first: *const usize,
        __last: *const usize,
        __result: *mut usize,
    ) -> __in_out_result<*const usize, *mut usize> {
        __copy_backward_trivial_impl_const_usize_usize(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __Cr___copy_backward_trivial_impl_T_T_T_68_d3f51::<_In>(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_backward_92f4(
    __first: *const usize,
    __last: *const usize,
    __result: *mut usize,
) -> __in_out_result<*const usize, *mut usize> {
    __copy_move_unwrap_iters_4ca6(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_backward<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_93eaf::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_backward_const_usize_ptr_usize_ptr(
    __first: *const usize,
    __last: *const usize,
    __result: *mut usize,
) -> *mut usize {
    __copy_backward_92f4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_backward<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __copy_backward::<T>(__first, __last, __result).__out_
}
