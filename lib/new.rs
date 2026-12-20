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

pub type align_val_t = usize;

#[inline]
pub unsafe fn __is_overaligned_for_new(__align: usize) -> bool { __align > 16 }

#[inline]
pub unsafe fn __is_overaligned_for_new_2(__align: usize) -> bool { __align > 16 }

#[inline]
pub unsafe fn __libcpp_allocate<_Tp: Copy>(__n: __element_count, __align: usize) -> *mut _Tp {
    let size = __n.wrapping_mul(size_of::<_Tp>());
    if __is_overaligned_for_new_2(__align) {
        return rt::operator_new_aligned(size, __align) as *mut _Tp;
    }
    rt::operator_new(size) as *mut _Tp
}

#[inline]
pub unsafe fn __libcpp_allocate_3<_Tp: Copy>(__n: __element_count, __align: usize) -> *mut _Tp {
    let size = __n * size_of::<_Tp>();
    if __is_overaligned_for_new_2(__align) {
        return rt::operator_new_aligned(size, __align) as *mut _Tp;
    }
    rt::operator_new(size) as *mut _Tp
}

#[inline]
pub unsafe fn __libcpp_allocate_4<_Tp: Copy>(__n: __element_count, __align: usize) -> *mut _Tp {
    let size = __n * size_of::<_Tp>();
    if __is_overaligned_for_new(__align) {
        return rt::operator_new_aligned(size, __align) as *mut _Tp;
    }
    rt::operator_new(size) as *mut _Tp
}

#[inline]
pub unsafe fn __libcpp_allocate_2<_Tp: Copy>(__n: __element_count, __align: usize) -> *mut _Tp {
    let size = __n.wrapping_mul(size_of::<_Tp>());
    if __is_overaligned_for_new(__align) {
        return rt::operator_new_aligned(size, __align) as *mut _Tp;
    }
    rt::operator_new(size) as *mut _Tp
}

#[inline]
pub unsafe fn __libcpp_deallocate<_Tp: Copy>(__ptr: *mut _Tp, __n: __element_count, __align: usize) {
    if __is_overaligned_for_new_2(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void, __align);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2<_Tp: Copy>(__ptr: *mut _Tp, __n: __element_count, __align: usize) {
    if __is_overaligned_for_new(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void, __align);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized<_Tp: Copy>(__ptr: *mut _Tp, __align: usize) {
    if __is_overaligned_for_new_2(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void, __align);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_alloc {
    pub base: exception,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_array_new_length {
    pub base: bad_alloc,
}

impl rt::Destroy for bad_array_new_length {
    #[inline(always)]
    unsafe fn destroy(this: *mut bad_array_new_length) { dispose_42(this) }
}

#[inline]
pub unsafe fn __throw_bad_array_new_length() {
    let thrown = rt::exception::<bad_array_new_length>();
    construct_13(thrown);
    rt::throw(
        thrown,
        &[rt::Kind(c"St20bad_array_new_length", 0), rt::Kind(c"St9bad_alloc", 0), rt::Kind(c"St9exception", 0)],
    );
    return rt::nothing();
}

#[inline]
pub unsafe fn launder<T: Copy>(__p: T) -> T { __p }

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/new.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
