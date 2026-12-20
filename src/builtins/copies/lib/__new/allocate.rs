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
use crate::src::builtins::copies::lib::__hash_table::{__hash_node_base_df3f, __hash_node_e5e0};
use crate::src::builtins::copies::lib::__memory::unique_ptr::{
    unique_ptr_Block, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__tree::__tree_node___value_type_string_i32_void_ptr;
use crate::src::builtins::copies::lib::list::__list_node_CodeAssemblerLabel_void_ptr;
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
use crate::src::copies::lib::__tree::__tree_node_0dde;

#[inline]
pub unsafe fn __libcpp_allocate_26d1(__n: __element_count, __align: usize) -> *mut __hash_node_e5e0 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e5e0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_e5e0;
    }
    rt::operator_new(size) as *mut __hash_node_e5e0
}

#[inline]
pub unsafe fn __libcpp_allocate_2be8(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_df3f {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_df3f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_df3f;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_df3f
}

#[inline]
pub unsafe fn __libcpp_allocate_7571(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_CodeAssemblerLabel_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_CodeAssemblerLabel_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_CodeAssemblerLabel_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_CodeAssemblerLabel_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_bf07(__n: __element_count, __align: usize) -> *mut __tree_node_0dde {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0dde>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_0dde;
    }
    rt::operator_new(size) as *mut __tree_node_0dde
}

#[inline]
pub unsafe fn __libcpp_allocate_043e(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_string_i32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_string_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_string_i32_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_string_i32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_CodeAssemblerLabel(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_CodeAssemblerLabel {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CodeAssemblerLabel>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_CodeAssemblerLabel;
    }
    rt::operator_new(size) as *mut unique_ptr_CodeAssemblerLabel
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Block(__n: __element_count, __align: usize) -> *mut unique_ptr_Block {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Block>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Block;
    }
    rt::operator_new(size) as *mut unique_ptr_Block
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Handler(__n: __element_count, __align: usize) -> *mut unique_ptr_Handler {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Handler>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Handler;
    }
    rt::operator_new(size) as *mut unique_ptr_Handler
}

#[inline]
pub unsafe fn __libcpp_allocate_CodeAssemblerLabel_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut CodeAssemblerLabel {
    let size: usize = __n.wrapping_mul(size_of::<*mut CodeAssemblerLabel>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut CodeAssemblerLabel;
    }
    rt::operator_new(size) as *mut *mut CodeAssemblerLabel
}

#[inline]
pub unsafe fn __libcpp_deallocate_92a9(__ptr: *mut __hash_node_e5e0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e5e0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f4ad(__ptr: *mut *mut __hash_node_base_df3f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_df3f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2af2(
    __ptr: *mut __list_node_CodeAssemblerLabel_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_CodeAssemblerLabel_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e10b(__ptr: *mut __tree_node_0dde, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0dde>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5338(
    __ptr: *mut __tree_node___value_type_string_i32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_string_i32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_CodeAssemblerLabel(
    __ptr: *mut unique_ptr_CodeAssemblerLabel,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_CodeAssemblerLabel>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Block(__ptr: *mut unique_ptr_Block, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Block>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Handler(
    __ptr: *mut unique_ptr_Handler,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Handler>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CodeAssemblerLabel_ptr(
    __ptr: *mut *mut CodeAssemblerLabel,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut CodeAssemblerLabel>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
