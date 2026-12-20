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

use crate::lib::__new::align_val_t::align_val_t;
use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::src::copies::lib::__utility::pair::pair_usize_i32;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_pair_usize_i32_8c0d;
use crate::test_::unittests::copies::lib::__new::allocate::__libcpp_deallocate_unsized_pair_usize_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temporary_buffer_deleter_pair_usize_i32 {
    pub __count_: isize,
}

impl __temporary_buffer_deleter_pair_usize_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __count_: 0 } }

    #[inline]
    pub unsafe fn new_isize(__count: isize) -> Self { Self { __count_: __count } }

    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut pair_usize_i32) {
        __libcpp_deallocate_unsized_pair_usize_i32(__ptr, align_of::<pair_usize_i32>());
    }
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer_pair_usize_i32(mut __count: isize) -> unique_ptr_pair_usize_i32_8c0d {
    let mut ptr: *mut pair_usize_i32 = std::ptr::null_mut::<pair_usize_i32>();
    let max_count = ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<pair_usize_i32>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_e19b5(align_of::<pair_usize_i32>()) {
            let al: align_val_t = align_of::<pair_usize_i32>();
            ptr = rt::operator_new_aligned_nothrow((__count as usize).wrapping_mul(size_of::<pair_usize_i32>()), al)
                as *mut pair_usize_i32;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<pair_usize_i32>()))
                as *mut pair_usize_i32;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    unique_ptr_pair_usize_i32_8c0d::new_93c1(ptr, __temporary_buffer_deleter_pair_usize_i32::new_isize(__count))
}
