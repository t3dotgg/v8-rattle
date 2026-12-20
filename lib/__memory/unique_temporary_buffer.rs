// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_temporary_buffer.h

use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_b539b;
use crate::lib::__new::align_val_t::align_val_t;
use crate::lib::__new::allocate::{__Cr___is_overaligned_for_new_usize_e19b5, __libcpp_deallocate_unsized};
use crate::lib::__utility::pair::pair;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::Builder_Slot;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::Node;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temporary_buffer_deleter<_Tp> {
    /// ignored in non-constant evaluation
    pub __count_: isize,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "v8")]
pub type __temporary_buffer_deleter_pair_i32_Node_ptr = __temporary_buffer_deleter<pair<i32, *mut Node>>;

#[cfg(feature = "redline")]
pub type __temporary_buffer_deleter_pair_Slot_Statement_ptr =
    __temporary_buffer_deleter<pair<Builder_Slot, *mut Statement>>;

pub type __temporary_buffer_deleter_pair_usize_i32 = __temporary_buffer_deleter<pair<usize, i32>>;

impl<_Tp: Copy> __temporary_buffer_deleter<_Tp> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __count_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn new_isize(__count: isize) -> Self { Self { __count_: __count, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut _Tp) {
        __libcpp_deallocate_unsized::<_Tp>(__ptr, align_of::<_Tp>());
    }
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer<_Tp: Copy>(
    mut __count: isize,
) -> __Cr_unique_ptr_b539b<_Tp, __temporary_buffer_deleter<_Tp>, _Tp> {
    let mut ptr: *mut _Tp = std::ptr::null_mut::<_Tp>();
    let max_count = ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<_Tp>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_e19b5(align_of::<_Tp>()) {
            let al: align_val_t = align_of::<_Tp>();
            ptr = rt::operator_new_aligned_nothrow((__count as usize).wrapping_mul(size_of::<_Tp>()), al) as *mut _Tp;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<_Tp>())) as *mut _Tp;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    __Cr_unique_ptr_b539b::<_Tp, __temporary_buffer_deleter<_Tp>, _Tp>::new_T_T_176(
        ptr,
        __temporary_buffer_deleter::<_Tp>::new_isize(__count),
    )
}
