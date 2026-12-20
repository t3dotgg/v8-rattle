// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/pointer_traits.h

use crate::include::v8_persistent_handle::{Global_ArrayBuffer, Global_SharedArrayBuffer, Global_WasmModuleObject};
use crate::lib::__hash_table::{__hash_node_459f, __hash_node_base_db03};
use crate::lib::__memory::pointer_traits::{
    pointer_traits_264a, pointer_traits___tree_node_base_void_ptr_ptr, pointer_traits_ee1e,
};
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_e6e27;
use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_Global_ArrayBuffer_ptr;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_Global_ArrayBuffer;
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__hash_table::{
    __hash_node_53bb, __hash_node_590e, __hash_node_b4a9, __hash_node_base_0b61, __hash_node_base_256c,
    __hash_node_base_327d, __hash_node_base_5a7b, __hash_node_base_683f, __hash_node_base_779f, __hash_node_base_aa4e,
    __hash_node_e68e, __hash_node_shared_ptr_Worker_void_ptr,
};
use crate::src::d8::copies::lib::__iterator::wrap_iter::__wrap_iter_pair_string_Counter_ptr_ptr;
use crate::src::d8::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_1142, __shared_ptr_emplace_53f5, __shared_ptr_emplace_9352,
    __shared_ptr_emplace_AsyncHooksWrap_2d72, __shared_ptr_emplace_Worker_allocator_Worker, shared_ptr_AsyncHooksWrap,
};
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__tree::{
    __tree_node_60e9, __tree_node_6a53, __tree_node_87d6, __tree_node_be16, __tree_node_c5ae, __tree_node_d746,
    __tree_node_shared_ptr_Worker_void_ptr,
};
use crate::src::d8::copies::lib::__utility::pair::{
    pair_4c43, pair_54d3, pair_9589, pair_Global_String__Global_Module, pair_b085, pair_const_Global_Module_string,
    pair_const_string_Counter_ptr, pair_const_string_TimeTicks, pair_const_string_f64, pair_const_void_ptr_void_ptr,
    pair_ef31, pair_f574, pair_string_Counter_ptr,
};
use crate::src::d8::copies::lib::map::__map_iterator_fbf0;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_06aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9070 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_441a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6b0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a291 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_19b1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6d21 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8055 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ac65 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b316 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_448c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a391 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a776 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7862 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e04e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b8f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a68b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7bf2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_66e6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_59cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_72bb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ef25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_f64_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5244 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_TimeTicks_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_24e7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7e71 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d06d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_void_ptr_void_ptr_ptr {
    pub _empty: u8,
}

impl pointer_traits_06aa {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_ef31) -> *const pair_ef31 { __r }
}

impl pointer_traits_9070 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_779f) -> *mut __hash_node_base_779f { __r }
}

impl pointer_traits_264a {
    #[inline]
    pub unsafe fn __Cr_pointer_to___hash_node_base_db03_ref_95815(
        __r: *mut __hash_node_base_db03,
    ) -> *mut __hash_node_base_db03 {
        __r
    }
}

impl pointer_traits_441a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_aa4e) -> *mut __hash_node_base_aa4e { __r }
}

impl pointer_traits_6b0e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_327d) -> *mut __hash_node_base_327d { __r }
}

impl pointer_traits_a291 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_683f) -> *mut __hash_node_base_683f { __r }
}

impl pointer_traits_19b1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_0b61) -> *mut __hash_node_base_0b61 { __r }
}

impl pointer_traits_7773 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_5a7b) -> *mut __hash_node_base_5a7b { __r }
}

impl pointer_traits_6d21 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_256c) -> *mut __hash_node_base_256c { __r }
}

impl pointer_traits_8055 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_53f5) -> *mut __shared_ptr_emplace_53f5 { __r }
}

impl pointer_traits_ac65 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_AsyncHooksWrap_2d72,
    ) -> *mut __shared_ptr_emplace_AsyncHooksWrap_2d72 {
        __r
    }
}

impl pointer_traits_b316 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_9352) -> *mut __shared_ptr_emplace_9352 { __r }
}

impl pointer_traits_448c {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_1142) -> *mut __shared_ptr_emplace_1142 { __r }
}

impl pointer_traits_a391 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_Worker_allocator_Worker,
    ) -> *mut __shared_ptr_emplace_Worker_allocator_Worker {
        __r
    }
}

impl pointer_traits_a776 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_be16) -> *mut __tree_node_be16 { __r }
}

impl pointer_traits_7862 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_87d6) -> *mut __tree_node_87d6 { __r }
}

impl pointer_traits_e04e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6a53) -> *mut __tree_node_6a53 { __r }
}

impl pointer_traits_b8f1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d746) -> *mut __tree_node_d746 { __r }
}

impl pointer_traits_a68b {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_60e9) -> *mut __tree_node_60e9 { __r }
}

impl pointer_traits_7bf2 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_c5ae) -> *mut __tree_node_c5ae { __r }
}

impl pointer_traits_66e6 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node_shared_ptr_Worker_void_ptr,
    ) -> *mut __tree_node_shared_ptr_Worker_void_ptr {
        __r
    }
}

impl pointer_traits_59cf {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_9589) -> *mut pair_9589 { __r }
}

impl pointer_traits_72bb {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_4c43) -> *mut pair_4c43 { __r }
}

impl pointer_traits_ef25 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_f574) -> *mut pair_f574 { __r }
}

impl pointer_traits_pair_const_string_f64_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_f64) -> *mut pair_const_string_f64 { __r }
}

impl pointer_traits_5244 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_Counter_ptr) -> *mut pair_const_string_Counter_ptr { __r }
}

impl pointer_traits_pair_const_string_TimeTicks_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_TimeTicks) -> *mut pair_const_string_TimeTicks { __r }
}

impl pointer_traits_24e7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_Global_Module_string) -> *mut pair_const_Global_Module_string { __r }
}

impl pointer_traits_7e71 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_54d3) -> *mut pair_54d3 { __r }
}

impl pointer_traits_d06d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_b085) -> *mut pair_b085 { __r }
}

impl pointer_traits_pair_const_void_ptr_void_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_void_ptr_void_ptr) -> *mut pair_const_void_ptr_void_ptr { __r }
}

#[inline]
pub unsafe fn __to_address_ExecutionItem(
    __p: *mut TryExecuteBundle_ExecutionItem,
) -> *mut TryExecuteBundle_ExecutionItem {
    __p
}

#[inline]
pub unsafe fn __to_address_const_shared_ptr_BackingStore(
    __p: *const __Cr_shared_ptr_BackingStore_e6e27,
) -> *const __Cr_shared_ptr_BackingStore_e6e27 {
    __p
}

#[inline]
pub unsafe fn __to_address_7e70(__p: *mut __hash_node_590e) -> *mut __hash_node_590e { __p }

#[inline]
pub unsafe fn __to_address_ab36(__p: *mut __hash_node_459f) -> *mut __hash_node_459f { __p }

#[inline]
pub unsafe fn __to_address_5bf4(__p: *mut __hash_node_53bb) -> *mut __hash_node_53bb { __p }

#[inline]
pub unsafe fn __to_address_3739(__p: *mut __hash_node_b4a9) -> *mut __hash_node_b4a9 { __p }

#[inline]
pub unsafe fn __to_address_3231(__p: *mut __hash_node_e68e) -> *mut __hash_node_e68e { __p }

#[inline]
pub unsafe fn __to_address_bf70(
    __p: *mut __hash_node_shared_ptr_Worker_void_ptr,
) -> *mut __hash_node_shared_ptr_Worker_void_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_19ff(__p: *mut *mut __hash_node_base_779f) -> *mut *mut __hash_node_base_779f { __p }

#[inline]
pub unsafe fn __to_address_0707(__p: *mut *mut __hash_node_base_db03) -> *mut *mut __hash_node_base_db03 { __p }

#[inline]
pub unsafe fn __to_address_f670(__p: *mut *mut __hash_node_base_aa4e) -> *mut *mut __hash_node_base_aa4e { __p }

#[inline]
pub unsafe fn __to_address_2a7b(__p: *mut *mut __hash_node_base_327d) -> *mut *mut __hash_node_base_327d { __p }

#[inline]
pub unsafe fn __to_address_7538(__p: *mut *mut __hash_node_base_683f) -> *mut *mut __hash_node_base_683f { __p }

#[inline]
pub unsafe fn __to_address_89af(__p: *mut *mut __hash_node_base_0b61) -> *mut *mut __hash_node_base_0b61 { __p }

#[inline]
pub unsafe fn __to_address_0464(__p: *mut *mut __hash_node_base_5a7b) -> *mut *mut __hash_node_base_5a7b { __p }

#[inline]
pub unsafe fn __to_address_8beb(__p: *mut *mut __hash_node_base_256c) -> *mut *mut __hash_node_base_256c { __p }

#[inline]
pub unsafe fn __to_address_2844(__p: *mut __map_iterator_fbf0) -> *mut __map_iterator_fbf0 { __p }

#[inline]
pub unsafe fn __to_address_ab25(__p: *mut __shared_ptr_emplace_53f5) -> *mut __shared_ptr_emplace_53f5 { __p }

#[inline]
pub unsafe fn __to_address_51f8(
    __p: *mut __shared_ptr_emplace_AsyncHooksWrap_2d72,
) -> *mut __shared_ptr_emplace_AsyncHooksWrap_2d72 {
    __p
}

#[inline]
pub unsafe fn __to_address_f652(__p: *mut __shared_ptr_emplace_9352) -> *mut __shared_ptr_emplace_9352 { __p }

#[inline]
pub unsafe fn __to_address_a492(__p: *mut __shared_ptr_emplace_1142) -> *mut __shared_ptr_emplace_1142 { __p }

#[inline]
pub unsafe fn __to_address_a5d1(
    __p: *mut __shared_ptr_emplace_Worker_allocator_Worker,
) -> *mut __shared_ptr_emplace_Worker_allocator_Worker {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_string_Counter_ptr(__p: *mut pair_string_Counter_ptr) -> *mut pair_string_Counter_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_d4de(__p: *mut pair_Global_String__Global_Module) -> *mut pair_Global_String__Global_Module {
    __p
}

#[inline]
pub unsafe fn __to_address_shared_ptr_AsyncHooksWrap(
    __p: *mut shared_ptr_AsyncHooksWrap,
) -> *mut shared_ptr_AsyncHooksWrap {
    __p
}

#[inline]
pub unsafe fn __to_address_49cd(__p: *mut tuple_Global_Promise_67ea) -> *mut tuple_Global_Promise_67ea { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_SerializationData(
    __p: *mut unique_ptr_SerializationData,
) -> *mut unique_ptr_SerializationData {
    __p
}

#[inline]
pub unsafe fn __to_address_AsyncContext_ptr(__p: *mut *mut AsyncContext) -> *mut *mut AsyncContext { __p }

#[inline]
pub unsafe fn __to_address_BundlePart(__p: *mut BundlePart) -> *mut BundlePart { __p }

#[inline]
pub unsafe fn __to_address_Global_SharedArrayBuffer(
    __p: *mut Global_SharedArrayBuffer,
) -> *mut Global_SharedArrayBuffer {
    __p
}

#[inline]
pub unsafe fn __to_address_Global_WasmModuleObject(__p: *mut Global_WasmModuleObject) -> *mut Global_WasmModuleObject {
    __p
}

#[inline]
pub unsafe fn __to_address_Realm(__p: *mut Realm) -> *mut Realm { __p }

#[inline]
pub unsafe fn __to_address_f98f(__p: __wrap_iter_pair_string_Counter_ptr_ptr) -> *mut pair_string_Counter_ptr {
    __to_address_pair_string_Counter_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address_ef7d(__p: __wrap_iter_Global_ArrayBuffer_ptr) -> *mut Global_ArrayBuffer {
    __to_address_Global_ArrayBuffer(__p.op_arrow())
}

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_6e9c(
    __p: *mut __tree_node_be16,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f328(
    __p: *mut __tree_node_87d6,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_006d(
    __p: *mut __tree_node_6a53,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1f0b(
    __p: *mut __tree_node_d746,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8060(
    __p: *mut __tree_node_60e9,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e236(
    __p: *mut __tree_node_c5ae,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_982e(
    __p: *mut __tree_node_shared_ptr_Worker_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_aa77(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_be16 {
    if !__p.is_null() {
        pointer_traits_a776::pointer_to(__p as *mut __tree_node_be16)
    } else {
        std::ptr::null_mut::<__tree_node_be16>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f4b4(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_be16 {
    if !__p.is_null() {
        pointer_traits_a776::pointer_to(__p as *mut __tree_node_be16)
    } else {
        std::ptr::null_mut::<__tree_node_be16>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3a75(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_87d6 {
    if !__p.is_null() {
        pointer_traits_7862::pointer_to(__p as *mut __tree_node_87d6)
    } else {
        std::ptr::null_mut::<__tree_node_87d6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_77fc(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_87d6 {
    if !__p.is_null() {
        pointer_traits_7862::pointer_to(__p as *mut __tree_node_87d6)
    } else {
        std::ptr::null_mut::<__tree_node_87d6>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f5d1(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6a53 {
    if !__p.is_null() {
        pointer_traits_e04e::pointer_to(__p as *mut __tree_node_6a53)
    } else {
        std::ptr::null_mut::<__tree_node_6a53>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_461b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6a53 {
    if !__p.is_null() {
        pointer_traits_e04e::pointer_to(__p as *mut __tree_node_6a53)
    } else {
        std::ptr::null_mut::<__tree_node_6a53>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e68b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d746 {
    if !__p.is_null() {
        pointer_traits_b8f1::pointer_to(__p as *mut __tree_node_d746)
    } else {
        std::ptr::null_mut::<__tree_node_d746>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e4a6(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d746 {
    if !__p.is_null() {
        pointer_traits_b8f1::pointer_to(__p as *mut __tree_node_d746)
    } else {
        std::ptr::null_mut::<__tree_node_d746>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_869b(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_60e9 {
    if !__p.is_null() {
        pointer_traits_a68b::pointer_to(__p as *mut __tree_node_60e9)
    } else {
        std::ptr::null_mut::<__tree_node_60e9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4f7a(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_60e9 {
    if !__p.is_null() {
        pointer_traits_a68b::pointer_to(__p as *mut __tree_node_60e9)
    } else {
        std::ptr::null_mut::<__tree_node_60e9>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a1e2(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_c5ae {
    if !__p.is_null() {
        pointer_traits_7bf2::pointer_to(__p as *mut __tree_node_c5ae)
    } else {
        std::ptr::null_mut::<__tree_node_c5ae>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a081(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_c5ae {
    if !__p.is_null() {
        pointer_traits_7bf2::pointer_to(__p as *mut __tree_node_c5ae)
    } else {
        std::ptr::null_mut::<__tree_node_c5ae>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9f1f(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_shared_ptr_Worker_void_ptr {
    if !__p.is_null() {
        pointer_traits_66e6::pointer_to(__p as *mut __tree_node_shared_ptr_Worker_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_shared_ptr_Worker_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a429(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_shared_ptr_Worker_void_ptr {
    if !__p.is_null() {
        pointer_traits_66e6::pointer_to(__p as *mut __tree_node_shared_ptr_Worker_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_shared_ptr_Worker_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6400(__p: *mut __tree_node_be16) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8012(__p: *mut __tree_node_87d6) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d7da(__p: *mut __tree_node_6a53) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9341(__p: *mut __tree_node_d746) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_fa6b(__p: *mut __tree_node_60e9) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_862f(__p: *mut __tree_node_c5ae) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4595(
    __p: *mut __tree_node_shared_ptr_Worker_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}
