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

use crate::experimental::redline::copies::lib::__memory::unique_ptr::{unique_ptr_84a4, unique_ptr_u32_181a};
use crate::experimental::redline::copies::lib::__new::allocate::{
    __libcpp_deallocate_unsized_pair_Slot_Statement_ptr, __libcpp_deallocate_unsized_u32,
};
use crate::experimental::redline::copies::lib::__utility::pair::pair_Slot_Statement_ptr;
use crate::lib::__new::align_val_t::align_val_t;
use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temporary_buffer_deleter_pair_Slot_Statement_ptr {
    pub __count_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temporary_buffer_deleter_u32 {
    pub __count_: isize,
}

impl __temporary_buffer_deleter_pair_Slot_Statement_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __count_: 0 } }
}

impl __temporary_buffer_deleter_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __count_: 0 } }
}

impl __temporary_buffer_deleter_pair_Slot_Statement_ptr {
    #[inline]
    pub unsafe fn new_isize(__count: isize) -> Self { Self { __count_: __count } }
}

impl __temporary_buffer_deleter_u32 {
    #[inline]
    pub unsafe fn new_isize(__count: isize) -> Self { Self { __count_: __count } }
}

impl __temporary_buffer_deleter_pair_Slot_Statement_ptr {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut pair_Slot_Statement_ptr) {
        __libcpp_deallocate_unsized_pair_Slot_Statement_ptr(__ptr, align_of::<pair_Slot_Statement_ptr>());
    }
}

impl __temporary_buffer_deleter_u32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut u32) { __libcpp_deallocate_unsized_u32(__ptr, align_of::<u32>()); }
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer_pair_Slot_Statement_ptr(mut __count: isize) -> unique_ptr_84a4 {
    let mut ptr: *mut pair_Slot_Statement_ptr = std::ptr::null_mut::<pair_Slot_Statement_ptr>();
    let max_count =
        ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<pair_Slot_Statement_ptr>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_e19b5(align_of::<pair_Slot_Statement_ptr>()) {
            let al: align_val_t = align_of::<pair_Slot_Statement_ptr>();
            ptr = rt::operator_new_aligned_nothrow(
                (__count as usize).wrapping_mul(size_of::<pair_Slot_Statement_ptr>()),
                al,
            ) as *mut pair_Slot_Statement_ptr;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<pair_Slot_Statement_ptr>()))
                as *mut pair_Slot_Statement_ptr;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    unique_ptr_84a4::new_1169(ptr, __temporary_buffer_deleter_pair_Slot_Statement_ptr::new_isize(__count))
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer_u32(mut __count: isize) -> unique_ptr_u32_181a {
    let mut ptr: *mut u32 = std::ptr::null_mut::<u32>();
    let max_count = ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<u32>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_e19b5(align_of::<u32>()) {
            let al: align_val_t = align_of::<u32>();
            ptr = rt::operator_new_aligned_nothrow((__count as usize).wrapping_mul(size_of::<u32>()), al) as *mut u32;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<u32>())) as *mut u32;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    unique_ptr_u32_181a::new___temporary_buffer_deleter_u32_0_u32_ptr(
        ptr,
        __temporary_buffer_deleter_u32::new_isize(__count),
    )
}
