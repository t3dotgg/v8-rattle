//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::include::v8_persistent_handle::{Global_SharedArrayBuffer, Global_WasmModuleObject};
use crate::lib::__hash_table::{__hash_node_459f, __hash_node_base_db03};
use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::lib::__utility::element_count::__element_count;
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__hash_table::{
    __hash_node_53bb, __hash_node_590e, __hash_node_DynamicImportData_ptr_void_ptr, __hash_node_b4a9,
    __hash_node_base_0b61, __hash_node_base_256c, __hash_node_base_327d, __hash_node_base_5a7b, __hash_node_base_683f,
    __hash_node_base_779f, __hash_node_base_aa4e, __hash_node_e68e, __hash_node_f514,
    __hash_node_shared_ptr_Worker_void_ptr,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_1142, __shared_ptr_emplace_53f5, __shared_ptr_emplace_9352,
    __shared_ptr_emplace_AsyncHooksWrap_2d72, __shared_ptr_emplace_Worker_allocator_Worker, shared_ptr_AsyncHooksWrap,
};
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__tree::{
    __tree_node_60e9, __tree_node_6a53, __tree_node_87d6, __tree_node_be16, __tree_node_c5ae, __tree_node_d746,
    __tree_node_shared_ptr_Worker_void_ptr,
};
use crate::src::d8::copies::lib::__utility::pair::{pair_Global_String__Global_Module, pair_string_Counter_ptr};
use crate::src::d8::copies::lib::map::__map_iterator_fbf0;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

#[inline]
pub unsafe fn __libcpp_allocate_ExecutionItem(
    __n: __element_count,
    __align: usize,
) -> *mut TryExecuteBundle_ExecutionItem {
    let size: usize = __n.wrapping_mul(size_of::<TryExecuteBundle_ExecutionItem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TryExecuteBundle_ExecutionItem;
    }
    rt::operator_new(size) as *mut TryExecuteBundle_ExecutionItem
}

#[inline]
pub unsafe fn __libcpp_allocate_c1e9(__n: __element_count, __align: usize) -> *mut __hash_node_590e {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_590e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_590e;
    }
    rt::operator_new(size) as *mut __hash_node_590e
}

#[inline]
pub unsafe fn __libcpp_allocate_479c(__n: __element_count, __align: usize) -> *mut __hash_node_459f {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_459f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_459f;
    }
    rt::operator_new(size) as *mut __hash_node_459f
}

#[inline]
pub unsafe fn __libcpp_allocate_6baf(__n: __element_count, __align: usize) -> *mut __hash_node_53bb {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_53bb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_53bb;
    }
    rt::operator_new(size) as *mut __hash_node_53bb
}

#[inline]
pub unsafe fn __libcpp_allocate_740d(__n: __element_count, __align: usize) -> *mut __hash_node_b4a9 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_b4a9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_b4a9;
    }
    rt::operator_new(size) as *mut __hash_node_b4a9
}

#[inline]
pub unsafe fn __libcpp_allocate_a1cb(__n: __element_count, __align: usize) -> *mut __hash_node_e68e {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e68e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_e68e;
    }
    rt::operator_new(size) as *mut __hash_node_e68e
}

#[inline]
pub unsafe fn __libcpp_allocate_62e2(__n: __element_count, __align: usize) -> *mut __hash_node_f514 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_f514>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_f514;
    }
    rt::operator_new(size) as *mut __hash_node_f514
}

#[inline]
pub unsafe fn __libcpp_allocate_beab(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_shared_ptr_Worker_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_shared_ptr_Worker_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_shared_ptr_Worker_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_shared_ptr_Worker_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_5de2(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_DynamicImportData_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_DynamicImportData_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_DynamicImportData_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_DynamicImportData_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_4e77(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_779f {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_779f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_779f;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_779f
}

#[inline]
pub unsafe fn __libcpp_allocate_0c1e(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_db03 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_db03>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_db03;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_db03
}

#[inline]
pub unsafe fn __libcpp_allocate_ce94(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_aa4e {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_aa4e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_aa4e;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_aa4e
}

#[inline]
pub unsafe fn __libcpp_allocate_7ac8(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_327d {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_327d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_327d;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_327d
}

#[inline]
pub unsafe fn __libcpp_allocate_20a1(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_683f {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_683f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_683f;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_683f
}

#[inline]
pub unsafe fn __libcpp_allocate_4771(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_0b61 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0b61>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_0b61;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_0b61
}

#[inline]
pub unsafe fn __libcpp_allocate_dda1(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_5a7b {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5a7b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_5a7b;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_5a7b
}

#[inline]
pub unsafe fn __libcpp_allocate_e6b5(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_256c {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_256c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_256c;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_256c
}

#[inline]
pub unsafe fn __libcpp_allocate_983e(__n: __element_count, __align: usize) -> *mut __map_iterator_fbf0 {
    let size: usize = __n.wrapping_mul(size_of::<__map_iterator_fbf0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __map_iterator_fbf0;
    }
    rt::operator_new(size) as *mut __map_iterator_fbf0
}

#[inline]
pub unsafe fn __libcpp_allocate_3f60(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_53f5 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_53f5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_53f5;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_53f5
}

#[inline]
pub unsafe fn __libcpp_allocate_65d6(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_AsyncHooksWrap_2d72 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_AsyncHooksWrap_2d72>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_AsyncHooksWrap_2d72;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_AsyncHooksWrap_2d72
}

#[inline]
pub unsafe fn __libcpp_allocate_95bc(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_9352 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_9352>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_9352;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_9352
}

#[inline]
pub unsafe fn __libcpp_allocate_aa82(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_1142 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_1142>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_1142;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_1142
}

#[inline]
pub unsafe fn __libcpp_allocate_546f(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_Worker_allocator_Worker {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_Worker_allocator_Worker>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_Worker_allocator_Worker;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_Worker_allocator_Worker
}

#[inline]
pub unsafe fn __libcpp_allocate_da00(__n: __element_count, __align: usize) -> *mut __tree_node_be16 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_be16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_be16;
    }
    rt::operator_new(size) as *mut __tree_node_be16
}

#[inline]
pub unsafe fn __libcpp_allocate_e689(__n: __element_count, __align: usize) -> *mut __tree_node_87d6 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_87d6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_87d6;
    }
    rt::operator_new(size) as *mut __tree_node_87d6
}

#[inline]
pub unsafe fn __libcpp_allocate_fcca(__n: __element_count, __align: usize) -> *mut __tree_node_6a53 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_6a53>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_6a53;
    }
    rt::operator_new(size) as *mut __tree_node_6a53
}

#[inline]
pub unsafe fn __libcpp_allocate_17d3(__n: __element_count, __align: usize) -> *mut __tree_node_d746 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_d746>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_d746;
    }
    rt::operator_new(size) as *mut __tree_node_d746
}

#[inline]
pub unsafe fn __libcpp_allocate_14f2(__n: __element_count, __align: usize) -> *mut __tree_node_60e9 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_60e9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_60e9;
    }
    rt::operator_new(size) as *mut __tree_node_60e9
}

#[inline]
pub unsafe fn __libcpp_allocate_a227(__n: __element_count, __align: usize) -> *mut __tree_node_c5ae {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_c5ae>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_c5ae;
    }
    rt::operator_new(size) as *mut __tree_node_c5ae
}

#[inline]
pub unsafe fn __libcpp_allocate_dde7(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_shared_ptr_Worker_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_shared_ptr_Worker_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_shared_ptr_Worker_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_shared_ptr_Worker_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_Counter_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut pair_string_Counter_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_Counter_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_Counter_ptr;
    }
    rt::operator_new(size) as *mut pair_string_Counter_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_2af5(__n: __element_count, __align: usize) -> *mut pair_Global_String__Global_Module {
    let size: usize = __n.wrapping_mul(size_of::<pair_Global_String__Global_Module>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_Global_String__Global_Module;
    }
    rt::operator_new(size) as *mut pair_Global_String__Global_Module
}

#[inline]
pub unsafe fn __libcpp_allocate_shared_ptr_AsyncHooksWrap(
    __n: __element_count,
    __align: usize,
) -> *mut shared_ptr_AsyncHooksWrap {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_AsyncHooksWrap>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut shared_ptr_AsyncHooksWrap;
    }
    rt::operator_new(size) as *mut shared_ptr_AsyncHooksWrap
}

#[inline]
pub unsafe fn __libcpp_allocate_16a4(__n: __element_count, __align: usize) -> *mut tuple_Global_Promise_67ea {
    let size: usize = __n.wrapping_mul(size_of::<tuple_Global_Promise_67ea>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut tuple_Global_Promise_67ea;
    }
    rt::operator_new(size) as *mut tuple_Global_Promise_67ea
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_SerializationData(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_SerializationData {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SerializationData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_SerializationData;
    }
    rt::operator_new(size) as *mut unique_ptr_SerializationData
}

#[inline]
pub unsafe fn __libcpp_allocate_AsyncContext_ptr(__n: __element_count, __align: usize) -> *mut *mut AsyncContext {
    let size: usize = __n.wrapping_mul(size_of::<*mut AsyncContext>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut AsyncContext;
    }
    rt::operator_new(size) as *mut *mut AsyncContext
}

#[inline]
pub unsafe fn __libcpp_allocate_AsyncContext(__n: __element_count, __align: usize) -> *mut AsyncContext {
    let size: usize = __n.wrapping_mul(size_of::<AsyncContext>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AsyncContext;
    }
    rt::operator_new(size) as *mut AsyncContext
}

#[inline]
pub unsafe fn __libcpp_allocate_BundlePart(__n: __element_count, __align: usize) -> *mut BundlePart {
    let size: usize = __n.wrapping_mul(size_of::<BundlePart>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BundlePart;
    }
    rt::operator_new(size) as *mut BundlePart
}

#[inline]
pub unsafe fn __libcpp_allocate_Global_SharedArrayBuffer(
    __n: __element_count,
    __align: usize,
) -> *mut Global_SharedArrayBuffer {
    let size: usize = __n.wrapping_mul(size_of::<Global_SharedArrayBuffer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Global_SharedArrayBuffer;
    }
    rt::operator_new(size) as *mut Global_SharedArrayBuffer
}

#[inline]
pub unsafe fn __libcpp_allocate_Global_WasmModuleObject(
    __n: __element_count,
    __align: usize,
) -> *mut Global_WasmModuleObject {
    let size: usize = __n.wrapping_mul(size_of::<Global_WasmModuleObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Global_WasmModuleObject;
    }
    rt::operator_new(size) as *mut Global_WasmModuleObject
}

#[inline]
pub unsafe fn __libcpp_allocate_Realm(__n: __element_count, __align: usize) -> *mut Realm {
    let size: usize = __n.wrapping_mul(size_of::<Realm>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Realm;
    }
    rt::operator_new(size) as *mut Realm
}

#[inline]
pub unsafe fn __libcpp_deallocate_ExecutionItem(
    __ptr: *mut TryExecuteBundle_ExecutionItem,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<TryExecuteBundle_ExecutionItem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a6f9(__ptr: *mut __hash_node_590e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_590e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d9aa(__ptr: *mut __hash_node_459f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_459f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_faf7(__ptr: *mut __hash_node_53bb, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_53bb>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c10f(__ptr: *mut __hash_node_b4a9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_b4a9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8ddc(__ptr: *mut __hash_node_e68e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e68e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e7d2(__ptr: *mut __hash_node_f514, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_f514>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_015d(
    __ptr: *mut __hash_node_shared_ptr_Worker_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_shared_ptr_Worker_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_937d(
    __ptr: *mut __hash_node_DynamicImportData_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_DynamicImportData_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7e75(__ptr: *mut *mut __hash_node_base_779f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_779f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7f69(__ptr: *mut *mut __hash_node_base_db03, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_db03>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4082(__ptr: *mut *mut __hash_node_base_aa4e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_aa4e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ec64(__ptr: *mut *mut __hash_node_base_327d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_327d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b916(__ptr: *mut *mut __hash_node_base_683f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_683f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_32cd(__ptr: *mut *mut __hash_node_base_0b61, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0b61>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8d0d(__ptr: *mut *mut __hash_node_base_5a7b, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5a7b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5c62(__ptr: *mut *mut __hash_node_base_256c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_256c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4d3b(__ptr: *mut __map_iterator_fbf0, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__map_iterator_fbf0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_25f8(__ptr: *mut __shared_ptr_emplace_53f5, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_53f5>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5730(
    __ptr: *mut __shared_ptr_emplace_AsyncHooksWrap_2d72,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_AsyncHooksWrap_2d72>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_daf0(__ptr: *mut __shared_ptr_emplace_9352, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_9352>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_81c9(__ptr: *mut __shared_ptr_emplace_1142, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_1142>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a80b(
    __ptr: *mut __shared_ptr_emplace_Worker_allocator_Worker,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_Worker_allocator_Worker>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5d0f(__ptr: *mut __tree_node_be16, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_be16>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_dc88(__ptr: *mut __tree_node_87d6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_87d6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_fffd(__ptr: *mut __tree_node_6a53, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_6a53>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0a56(__ptr: *mut __tree_node_d746, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_d746>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ba5f(__ptr: *mut __tree_node_60e9, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_60e9>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_52fa(__ptr: *mut __tree_node_c5ae, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_c5ae>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4387(
    __ptr: *mut __tree_node_shared_ptr_Worker_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_shared_ptr_Worker_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_Counter_ptr(
    __ptr: *mut pair_string_Counter_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_Counter_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_83d5(
    __ptr: *mut pair_Global_String__Global_Module,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_Global_String__Global_Module>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_shared_ptr_AsyncHooksWrap(
    __ptr: *mut shared_ptr_AsyncHooksWrap,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_AsyncHooksWrap>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cd69(__ptr: *mut tuple_Global_Promise_67ea, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<tuple_Global_Promise_67ea>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_SerializationData(
    __ptr: *mut unique_ptr_SerializationData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SerializationData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AsyncContext_ptr(
    __ptr: *mut *mut AsyncContext,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut AsyncContext>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AsyncContext(__ptr: *mut AsyncContext, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<AsyncContext>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BundlePart(__ptr: *mut BundlePart, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<BundlePart>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Global_SharedArrayBuffer(
    __ptr: *mut Global_SharedArrayBuffer,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Global_SharedArrayBuffer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Global_WasmModuleObject(
    __ptr: *mut Global_WasmModuleObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Global_WasmModuleObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Realm(__ptr: *mut Realm, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Realm>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
