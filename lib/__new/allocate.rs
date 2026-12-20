//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::lib::__utility::element_count::__element_count;

#[inline]
pub unsafe fn __Cr___is_overaligned_for_new_usize_d9a6f(__align: usize) -> bool { __align > 16 }

#[inline]
pub unsafe fn __Cr___is_overaligned_for_new_usize_e19b5(__align: usize) -> bool { __align > 16 }

#[inline]
pub unsafe fn __Cr___libcpp_allocate___element_count_usize_35_e5a2f<_Tp: Copy>(
    __n: __element_count,
    __align: usize,
) -> *mut _Tp {
    let size = __n.wrapping_mul(size_of::<_Tp>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut _Tp;
    }
    rt::operator_new(size) as *mut _Tp
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate___element_count_usize_35_90c5d<_Tp: Copy>(
    __n: __element_count,
    __align: usize,
) -> *mut _Tp {
    let size = __n * size_of::<_Tp>();
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut _Tp;
    }
    rt::operator_new(size) as *mut _Tp
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate___element_count_usize_35_15d85<_Tp: Copy>(
    __n: __element_count,
    __align: usize,
) -> *mut _Tp {
    let size = __n * size_of::<_Tp>();
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut _Tp;
    }
    rt::operator_new(size) as *mut _Tp
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate___element_count_usize_35_bfd35<_Tp: Copy>(
    __n: __element_count,
    __align: usize,
) -> *mut _Tp {
    let size = __n.wrapping_mul(size_of::<_Tp>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut _Tp;
    }
    rt::operator_new(size) as *mut _Tp
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_T___element_count_usize_53_4db17<_Tp: Copy>(
    __ptr: *mut _Tp,
    __n: __element_count,
    __align: usize,
) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_T___element_count_usize_53_28483<_Tp: Copy>(
    __ptr: *mut _Tp,
    __n: __element_count,
    __align: usize,
) {
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized<_Tp: Copy>(__ptr: *mut _Tp, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
