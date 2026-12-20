//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_backward.h

use crate::src::compiler::backend::register_allocator::{UseInterval, UsePosition};
use crate::src::copies::lib::__algorithm::copy_move_common::{
    __Cr___copy_backward_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_68_6fcf6,
    __copy_backward_trivial_impl_UseInterval_UseInterval, __copy_backward_trivial_impl_UsePosition_ptr_UsePosition_ptr,
    __copy_backward_trivial_impl_const_usize_usize, __copy_move_unwrap_iters_4ca6, __copy_move_unwrap_iters_91ef,
    __copy_move_unwrap_iters_cb86, __copy_move_unwrap_iters_dc66,
};
use crate::src::copies::lib::__algorithm::in_out_result::{
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485, __in_out_result_UseInterval_ptr_UseInterval_ptr,
    __in_out_result_const_usize_ptr_usize_ptr, __in_out_result_d0de,
};
use crate::src::maglev::maglev_ir::Node;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_backward_impl__ClassicAlgPolicy {
    pub _empty: u8,
}

impl __copy_backward_impl__ClassicAlgPolicy {
    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_const_usize_usize_0(
        self,
        __first: *const usize,
        __last: *const usize,
        __result: *mut usize,
    ) -> __in_out_result_const_usize_ptr_usize_ptr {
        __copy_backward_trivial_impl_const_usize_usize(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_UseInterval_UseInterval_0(
        self,
        __first: *mut UseInterval,
        __last: *mut UseInterval,
        __result: *mut UseInterval,
    ) -> __in_out_result_UseInterval_ptr_UseInterval_ptr {
        __copy_backward_trivial_impl_UseInterval_UseInterval(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_UsePosition_ptr_c50c(
        self,
        __first: *mut *mut UsePosition,
        __last: *mut *mut UsePosition,
        __result: *mut *mut UsePosition,
    ) -> __in_out_result_d0de {
        __copy_backward_trivial_impl_UsePosition_ptr_UsePosition_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Node_ptr_Node_ptr_0(
        self,
        __first: *mut *mut Node,
        __last: *mut *mut Node,
        __result: *mut *mut Node,
    ) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 {
        __Cr___copy_backward_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_68_6fcf6(
            __first, __last, __result,
        )
    }
}

#[inline]
pub unsafe fn __copy_backward_92f4(
    __first: *const usize,
    __last: *const usize,
    __result: *mut usize,
) -> __in_out_result_const_usize_ptr_usize_ptr {
    __copy_move_unwrap_iters_4ca6(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_backward_820c(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __result: *mut UseInterval,
) -> __in_out_result_UseInterval_ptr_UseInterval_ptr {
    __copy_move_unwrap_iters_cb86(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_backward_cbe6(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __result: *mut *mut UsePosition,
) -> __in_out_result_d0de {
    __copy_move_unwrap_iters_91ef(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_backward_6fb1(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 {
    __copy_move_unwrap_iters_dc66(__first, __last, __result)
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
pub unsafe fn copy_backward_UseInterval_ptr_UseInterval_ptr(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __result: *mut UseInterval,
) -> *mut UseInterval {
    __copy_backward_820c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_backward_c20a(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __result: *mut *mut UsePosition,
) -> *mut *mut UsePosition {
    __copy_backward_cbe6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_backward_Node_ptr_ptr_Node_ptr_ptr(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) -> *mut *mut Node {
    __copy_backward_6fb1(__first, __last, __result).__out_
}
