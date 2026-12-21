//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/align_val_t.h, third_party/libc++/src/include/__new/allocate.h, third_party/libc++/src/include/__new/exceptions.h, third_party/libc++/src/include/__new/launder.h

use crate::imports::{construct_13, dispose_42};
use crate::lib::exception::exception;
use crate::lib::utility::__element_count;
use rt::{Place as _, Ptr, Text as _};

pub type align_val_t = usize;

#[inline]
pub unsafe fn __is_overaligned_for_new(__align: usize) -> bool { __align > 16 }

#[inline]
pub unsafe fn __is_overaligned_for_new_2(__align: usize) -> bool { __align > 16 }

#[inline]
pub unsafe fn __libcpp_allocate<_Tp: Copy>(__n: __element_count, __align: usize) -> Ptr<_Tp> {
    let size = __n.wrapping_mul(size_of::<_Tp>());
    if __is_overaligned_for_new_2(__align) {
        return rt::operator_new_aligned(size, __align).cast();
    }
    rt::operator_new(size).cast()
}

#[inline]
pub unsafe fn __libcpp_allocate_2<_Tp: Copy>(__n: __element_count, __align: usize) -> Ptr<_Tp> {
    let size = __n.wrapping_mul(size_of::<_Tp>());
    if __is_overaligned_for_new(__align) {
        return rt::operator_new_aligned(size, __align).cast();
    }
    rt::operator_new(size).cast()
}

#[inline]
pub unsafe fn __libcpp_deallocate<_Tp: Copy>(__ptr: Ptr<_Tp>, __n: __element_count, __align: usize) {
    if __is_overaligned_for_new_2(__align) {
        rt::operator_delete_aligned(__ptr.cast::<rt::c_void>(), __align);
        return;
    }
    rt::operator_delete(__ptr.cast::<rt::c_void>());
}

#[inline]
pub unsafe fn __libcpp_deallocate_2<_Tp: Copy>(__ptr: Ptr<_Tp>, __n: __element_count, __align: usize) {
    if __is_overaligned_for_new(__align) {
        rt::operator_delete_aligned(__ptr.cast::<rt::c_void>(), __align);
        return;
    }
    rt::operator_delete(__ptr.cast::<rt::c_void>());
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized<_Tp: Copy>(__ptr: Ptr<_Tp>, __align: usize) {
    if __is_overaligned_for_new_2(__align) {
        rt::operator_delete_aligned(__ptr.cast::<rt::c_void>(), __align);
        return;
    }
    rt::operator_delete(__ptr.cast::<rt::c_void>());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_alloc {
    pub base: exception,
}

rt::derives!(bad_alloc, base: exception);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_array_new_length {
    pub base: bad_alloc,
}

rt::derives!(bad_array_new_length, base: bad_alloc);

impl rt::Destroy for bad_array_new_length {
    #[inline(always)]
    unsafe fn destroy(this: *mut bad_array_new_length) { dispose_42(this) }
}

#[inline]
pub unsafe fn __throw_bad_array_new_length() {
    let thrown = rt::exception::<bad_array_new_length>();
    construct_13(thrown.raw());
    rt::throw(
        thrown,
        &[rt::Kind(c"St20bad_array_new_length", 0), rt::Kind(c"St9bad_alloc", 0), rt::Kind(c"St9exception", 0)],
    );
    return rt::nothing();
}

#[inline]
pub unsafe fn launder<_Tp: Copy>(__p: Ptr<_Tp>) -> Ptr<_Tp> { __p }

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/new.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
