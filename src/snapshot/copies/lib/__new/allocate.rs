//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::lib::__utility::element_count::__element_count;
use crate::src::snapshot::copies::lib::__hash_table::{__hash_node_base_9c0e, __hash_node_e202};
use crate::src::snapshot::copies::lib::__tree::__tree_node_8a31;
use crate::src::snapshot::copies::lib::list::__list_node_RootIndex_void_ptr;
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;

#[inline]
pub unsafe fn __libcpp_allocate_e8fe(__n: __element_count, __align: usize) -> *mut __hash_node_e202 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e202>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_e202;
    }
    rt::operator_new(size) as *mut __hash_node_e202
}

#[inline]
pub unsafe fn __libcpp_allocate_8453(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_9c0e {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9c0e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_9c0e;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_9c0e
}

#[inline]
pub unsafe fn __libcpp_allocate___list_node_RootIndex_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_RootIndex_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_RootIndex_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_RootIndex_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_RootIndex_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_dac8(__n: __element_count, __align: usize) -> *mut __tree_node_8a31 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8a31>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_8a31;
    }
    rt::operator_new(size) as *mut __tree_node_8a31
}

#[inline]
pub unsafe fn __libcpp_deallocate_1c38(__ptr: *mut __hash_node_e202, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e202>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3663(__ptr: *mut *mut __hash_node_base_9c0e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9c0e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___list_node_RootIndex_void_ptr(
    __ptr: *mut __list_node_RootIndex_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_RootIndex_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ca09(__ptr: *mut __tree_node_8a31, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_8a31>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_LabelInfo(__ptr: *mut LabelInfo, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<LabelInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
