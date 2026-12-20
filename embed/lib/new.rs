//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/align_val_t.h, third_party/libc++/src/include/__new/allocate.h, third_party/libc++/src/include/__new/exceptions.h, third_party/libc++/src/include/__new/launder.h
// What libv8.so has in another form than lib/new.rs, or alone.

use super::*;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;

#[inline]
pub unsafe fn __libcpp_allocate_fn(
    __n: __element_count,
    __align: usize,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    let size = __n.wrapping_mul(size_of::<Option<unsafe extern "C" fn(*mut Isolate)>>());
    if __is_overaligned_for_new_2(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Option<unsafe extern "C" fn(*mut Isolate)>;
    }
    rt::operator_new(size) as *mut Option<unsafe extern "C" fn(*mut Isolate)>
}

#[inline]
pub unsafe fn __libcpp_deallocate_fn(
    __ptr: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __n: __element_count,
    __align: usize,
) {
    if __is_overaligned_for_new_2(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void, __align);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
