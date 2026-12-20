//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_ArrayBuffer, Local_Context, Local_SharedArrayBuffer, Local_WasmModuleObject};
use crate::include::v8_persistent_handle::{
    Global_ArrayBuffer, Global_Context, Global_Module, Global_Promise, Global_SharedArrayBuffer, Global_String_,
    Global_Value, Global_WasmModuleObject,
};
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string;
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_e6e27;
use crate::lib::__split_buffer::{__split_buffer_size_layout_fe78, __split_buffer_string_a8b6};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__vector::layout::__vector_layout_string_allocator_string;
use crate::lib::__vector::vector::{vector_string, vector_string__ConstructTransaction};
use crate::lib::stdexcept::{__Cr___throw_length_error_i8_ptr_ab1ed, __Cr___throw_out_of_range_i8_ptr_e8486};
use crate::lib::string::string;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_Global_ArrayBuffer_ptr;
use crate::src::copies::lib::__memory::allocate_at_least::__allocate_at_least_c644;
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_3ff8, allocator_traits_allocator_Global_ArrayBuffer,
};
use crate::src::copies::lib::__memory::pointer_traits::{__to_address_Global_ArrayBuffer, __to_address_string};
use crate::src::copies::lib::__split_buffer::{__split_buffer_97bf, __split_buffer_size_layout_86cf};
use crate::src::copies::lib::__vector::layout::{__vector_layout_0198, __vector_layout_66e9, __vector_layout_fd44};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_shared_ptr_BackingStore_3182a, __Cr_vector_shared_ptr_BackingStore__ConstructTransaction_ed749,
    __Cr_vector_shared_ptr_BackingStore___destroy_vector_b4447, vector_CompiledWasmModule, vector_Global_ArrayBuffer,
    vector_Global_ArrayBuffer__ConstructTransaction,
};
use crate::src::d8::copies::include::v8_persistent_handle::Global_Message;
use crate::src::d8::copies::lib::__algorithm::move_::{move__48b1, move__e74a};
use crate::src::d8::copies::lib::__iterator::distance::distance_81b2;
use crate::src::d8::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_073e, __wrap_iter_6365, __wrap_iter_7663, __wrap_iter_9936, __wrap_iter_BundlePart_ptr,
    __wrap_iter_ExecutionItem_ptr, __wrap_iter_Global_SharedArrayBuffer_ptr, __wrap_iter_Global_WasmModuleObject_ptr,
    __wrap_iter_Realm_ptr, __wrap_iter_b26b, __wrap_iter_e6a0, __wrap_iter_pair_string_Counter_ptr_ptr,
    __wrap_iter_shared_ptr_AsyncHooksWrap_ptr, __wrap_iter_unique_ptr_SerializationData_ptr, op_eq_9fab,
    op_eq_unique_ptr_SerializationData_ptr, op_sub_2028, op_sub_d148,
};
use crate::src::d8::copies::lib::__memory::allocate_at_least::__allocate_at_least_5428;
use crate::src::d8::copies::lib::__memory::allocator_traits::{
    allocator_traits_1eb9, allocator_traits_5125, allocator_traits_706b, allocator_traits_7474, allocator_traits_81c8,
    allocator_traits_9496, allocator_traits_allocator_BundlePart, allocator_traits_allocator_ExecutionItem,
    allocator_traits_allocator_Realm, allocator_traits_be4d, allocator_traits_f8da,
};
use crate::src::d8::copies::lib::__memory::pointer_traits::{
    __to_address_2844, __to_address_49cd, __to_address_BundlePart, __to_address_ExecutionItem,
    __to_address_Global_SharedArrayBuffer, __to_address_Global_WasmModuleObject, __to_address_Realm, __to_address_d4de,
    __to_address_pair_string_Counter_ptr, __to_address_shared_ptr_AsyncHooksWrap,
    __to_address_unique_ptr_SerializationData,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_AsyncHooksWrap;
use crate::src::d8::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_copy_0f94, __uninitialized_allocator_copy_49dd,
};
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__split_buffer::{
    __split_buffer_28b4, __split_buffer_73f6, __split_buffer_8eb6, __split_buffer_9396, __split_buffer_9a72,
    __split_buffer_BundlePart_8f49, __split_buffer_ExecutionItem_a971, __split_buffer_Realm_9483, __split_buffer_b4b0,
    __split_buffer_bb6f, __split_buffer_size_layout_03ac, __split_buffer_size_layout_4337,
    __split_buffer_size_layout_5f7f, __split_buffer_size_layout_6982, __split_buffer_size_layout_7a5a,
    __split_buffer_size_layout_86a2, __split_buffer_size_layout_88ca, __split_buffer_size_layout_89b6,
    __split_buffer_size_layout_a3cf, __split_buffer_size_layout_d764,
};
use crate::src::d8::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions___destroy_vector_365ae,
    __Cr___exception_guard_noexceptions___destroy_vector_ec0bb,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a5ee6,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ccd00,
};
use crate::src::d8::copies::lib::__utility::pair::{pair_Global_String__Global_Module, pair_string_Counter_ptr};
use crate::src::d8::copies::lib::__vector::layout::{
    __vector_layout_4ddb, __vector_layout_4fcc, __vector_layout_77d9, __vector_layout_7820,
    __vector_layout_BundlePart_allocator_BundlePart, __vector_layout_ExecutionItem_c1da,
    __vector_layout_QuarantineSlot_9a10, __vector_layout_QuarantineSlot_b253, __vector_layout_Realm_allocator_Realm,
    __vector_layout_a774, __vector_layout_e631, __vector_layout_f39e, __vector_layout_fd03,
};
use crate::src::d8::copies::lib::map::__map_iterator_fbf0;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::copies::lib::unordered_map::__hash_map_iterator_a77a;
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ExecutionItem {
    pub __layout_: __vector_layout_ExecutionItem_c1da,
}

impl rt::Destroy for vector_ExecutionItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ExecutionItem) { vector_ExecutionItem::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_QuarantineSlot_629a {
    pub __layout_: __vector_layout_QuarantineSlot_b253,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_QuarantineSlot_c04c {
    pub __layout_: __vector_layout_QuarantineSlot_9a10,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_3d68 {
    pub __layout_: __vector_layout_77d9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_string_Counter_ptr {
    pub __layout_: __vector_layout_f39e,
}

impl rt::Destroy for vector_pair_string_Counter_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_Counter_ptr) { vector_pair_string_Counter_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_85a0 {
    pub __layout_: __vector_layout_fd03,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_shared_ptr_AsyncHooksWrap {
    pub __layout_: __vector_layout_a774,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_3df2 {
    pub __layout_: __vector_layout_e631,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SerializationData {
    pub __layout_: __vector_layout_7820,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BundlePart {
    pub __layout_: __vector_layout_BundlePart_allocator_BundlePart,
}

impl rt::Destroy for vector_BundlePart {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BundlePart) { vector_BundlePart::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_SharedArrayBuffer {
    pub __layout_: __vector_layout_4ddb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_WasmModuleObject {
    pub __layout_: __vector_layout_4fcc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Realm {
    pub __layout_: __vector_layout_Realm_allocator_Realm,
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_ExecutionItem_c1da::new() } }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_77d9::new() } }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_fd03::new() } }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_a774::new() } }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_e631::new() } }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_7820::new() } }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_BundlePart_allocator_BundlePart::new() } }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_4ddb::new() } }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_4fcc::new() } }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_Realm_allocator_Realm::new() } }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn ctor_b528(this: *mut Self, __first: __hash_map_iterator_a77a, __last: __hash_map_iterator_a77a) {
        (*this).__layout_ = __vector_layout_f39e::new();
        let n = distance_81b2(__first, __last) as usize;
        Self::__init_with_size_a32b(this, __first, __last, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ExecutionItem___destroy_vector {
    pub __vec_: *mut vector_ExecutionItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_3d68___destroy_vector {
    pub __vec_: *mut vector_3d68,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_string_Counter_ptr___destroy_vector {
    pub __vec_: *mut vector_pair_string_Counter_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_85a0___destroy_vector {
    pub __vec_: *mut vector_85a0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_shared_ptr_AsyncHooksWrap___destroy_vector {
    pub __vec_: *mut vector_shared_ptr_AsyncHooksWrap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_3df2___destroy_vector {
    pub __vec_: *mut vector_3df2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SerializationData___destroy_vector {
    pub __vec_: *mut vector_unique_ptr_SerializationData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BundlePart___destroy_vector {
    pub __vec_: *mut vector_BundlePart,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_SharedArrayBuffer___destroy_vector {
    pub __vec_: *mut vector_Global_SharedArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_WasmModuleObject___destroy_vector {
    pub __vec_: *mut vector_Global_WasmModuleObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Realm___destroy_vector {
    pub __vec_: *mut vector_Realm,
}

impl vector_ExecutionItem___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_ExecutionItem) -> Self { Self { __vec_: __vec } }
}

impl vector_3d68___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_3d68) -> Self { Self { __vec_: __vec } }
}

impl vector_pair_string_Counter_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_pair_string_Counter_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_85a0___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_85a0) -> Self { Self { __vec_: __vec } }
}

impl vector_shared_ptr_AsyncHooksWrap___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_shared_ptr_AsyncHooksWrap) -> Self { Self { __vec_: __vec } }
}

impl vector_3df2___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_3df2) -> Self { Self { __vec_: __vec } }
}

impl vector_unique_ptr_SerializationData___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_unique_ptr_SerializationData) -> Self { Self { __vec_: __vec } }
}

impl vector_BundlePart___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_BundlePart) -> Self { Self { __vec_: __vec } }
}

impl vector_Global_SharedArrayBuffer___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_Global_SharedArrayBuffer) -> Self { Self { __vec_: __vec } }
}

impl vector_Global_WasmModuleObject___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_Global_WasmModuleObject) -> Self { Self { __vec_: __vec } }
}

impl vector_Realm___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_Realm) -> Self { Self { __vec_: __vec } }
}

impl vector_ExecutionItem___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_ExecutionItem_c1da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ExecutionItem::clear((*this).__vec_);
            allocator_traits_allocator_ExecutionItem::deallocate(
                __vector_layout_ExecutionItem_c1da::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ExecutionItem_c1da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ExecutionItem::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_3d68___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_77d9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_3d68::clear((*this).__vec_);
            allocator_traits_1eb9::deallocate(
                __vector_layout_77d9::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_77d9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_3d68::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_pair_string_Counter_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_f39e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_string_Counter_ptr::clear((*this).__vec_);
            allocator_traits_f8da::deallocate(
                __vector_layout_f39e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f39e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_pair_string_Counter_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_85a0___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_fd03::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_85a0::clear((*this).__vec_);
            allocator_traits_9496::deallocate(
                __vector_layout_fd03::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_fd03::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_85a0::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_shared_ptr_AsyncHooksWrap___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_a774::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_shared_ptr_AsyncHooksWrap::clear((*this).__vec_);
            allocator_traits_7474::deallocate(
                __vector_layout_a774::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_a774::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_shared_ptr_AsyncHooksWrap::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_3df2___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_e631::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_3df2::clear((*this).__vec_);
            allocator_traits_706b::deallocate(
                __vector_layout_e631::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_e631::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_3df2::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_SerializationData___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_7820::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_SerializationData::clear((*this).__vec_);
            allocator_traits_81c8::deallocate(
                __vector_layout_7820::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_7820::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_SerializationData::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_BundlePart___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_BundlePart_allocator_BundlePart::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_BundlePart::clear((*this).__vec_);
            allocator_traits_allocator_BundlePart::deallocate(
                __vector_layout_BundlePart_allocator_BundlePart::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_BundlePart_allocator_BundlePart::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_BundlePart::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Global_SharedArrayBuffer___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_4ddb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Global_SharedArrayBuffer::clear((*this).__vec_);
            allocator_traits_5125::deallocate(
                __vector_layout_4ddb::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_4ddb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Global_SharedArrayBuffer::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Global_WasmModuleObject___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_4fcc::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Global_WasmModuleObject::clear((*this).__vec_);
            allocator_traits_be4d::deallocate(
                __vector_layout_4fcc::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_4fcc::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Global_WasmModuleObject::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Realm___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_Realm_allocator_Realm::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Realm::clear((*this).__vec_);
            allocator_traits_allocator_Realm::deallocate(
                __vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Realm_allocator_Realm::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Realm::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ExecutionItem___destroy_vector::call(&mut vector_ExecutionItem___destroy_vector::new(this));
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_3d68___destroy_vector::call(&mut vector_3d68___destroy_vector::new(this));
    }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_pair_string_Counter_ptr___destroy_vector::call(
            &mut vector_pair_string_Counter_ptr___destroy_vector::new(this),
        );
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_85a0___destroy_vector::call(&mut vector_85a0___destroy_vector::new(this));
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_shared_ptr_AsyncHooksWrap___destroy_vector::call(
            &mut vector_shared_ptr_AsyncHooksWrap___destroy_vector::new(this),
        );
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_3df2___destroy_vector::call(&mut vector_3df2___destroy_vector::new(this));
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_SerializationData___destroy_vector::call(
            &mut vector_unique_ptr_SerializationData___destroy_vector::new(this),
        );
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BundlePart___destroy_vector::call(&mut vector_BundlePart___destroy_vector::new(this));
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Global_SharedArrayBuffer___destroy_vector::call(
            &mut vector_Global_SharedArrayBuffer___destroy_vector::new(this),
        );
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Global_WasmModuleObject___destroy_vector::call(
            &mut vector_Global_WasmModuleObject___destroy_vector::new(this),
        );
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Realm___destroy_vector::call(&mut vector_Realm___destroy_vector::new(this));
    }
}

impl __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_66e9::new_allocator_shared_ptr_BackingStore_ref(
            allocator_traits_3ff8::select_on_container_copy_construction_3d9c(*__vector_layout_66e9::__alloc_const(
                &raw const (*__x).__layout_,
            )),
        );
        Self::__init_with_size_9374(
            this,
            __vector_layout_66e9::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_66e9::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign(this, __x, rt::zeroed!(true_type));
        this
    }
}

impl vector_ExecutionItem {
    //
    // Iterators
    //
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_ExecutionItem_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_ExecutionItem_ptr_0(__vector_layout_ExecutionItem_c1da::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_b26b {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_7d60(__vector_layout_77d9::__begin_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_pair_string_Counter_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_pair_string_Counter_ptr_ptr_0(__vector_layout_f39e::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_073e {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_fc63(__vector_layout_fd03::__begin_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_6365 {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_d81a(__vector_layout_e631::__begin_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_unique_ptr_SerializationData_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_25c7(__vector_layout_7820::__begin_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_BundlePart_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_BundlePart_ptr_0(
                __vector_layout_BundlePart_allocator_BundlePart::__begin_ptr(&raw mut (*this).__layout_),
            ),
        )
    }
}

impl vector_Global_ArrayBuffer {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_Global_ArrayBuffer_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Global_ArrayBuffer_ptr_0(__vector_layout_fd44::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_7663 {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_0662(__vector_layout_66e9::__begin_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_e6a0 {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_c7b3(__vector_layout_e631::__begin_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_9936 {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_daf2(__vector_layout_7820::__begin_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_ExecutionItem_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_ExecutionItem_ptr_0(__vector_layout_ExecutionItem_c1da::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_b26b {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_7d60(__vector_layout_77d9::__end_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_pair_string_Counter_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_pair_string_Counter_ptr_ptr_0(__vector_layout_f39e::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_073e {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_fc63(__vector_layout_fd03::__end_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_shared_ptr_AsyncHooksWrap_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_shared_ptr_AsyncHooksWrap_ptr_0(__vector_layout_a774::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_6365 {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_d81a(__vector_layout_e631::__end_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_unique_ptr_SerializationData_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_25c7(__vector_layout_7820::__end_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_BundlePart_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_BundlePart_ptr_0(
                __vector_layout_BundlePart_allocator_BundlePart::__end_ptr(&raw mut (*this).__layout_),
            ),
        )
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Global_SharedArrayBuffer_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Global_SharedArrayBuffer_ptr_0(__vector_layout_4ddb::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Global_WasmModuleObject_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Global_WasmModuleObject_ptr_0(__vector_layout_4fcc::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Realm_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Realm_ptr_0(__vector_layout_Realm_allocator_Realm::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_7663 {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_0662(__vector_layout_66e9::__end_ptr_const(&raw const (*this).__layout_)),
        )
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_rbegin_4fcfd(this: *mut Self) -> reverse_iterator___wrap_iter_string_ptr {
        reverse_iterator___wrap_iter_string_ptr::__Cr_new___wrap_iter_string_ptr_29abe(Self::__Cr_end_a9b74(this))
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __wrap_iter_e6a0 { Self::begin_const(this) }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __wrap_iter_9936 { Self::begin_const(this) }
}

impl vector_ExecutionItem {
    //
    // [vector.capacity], capacity
    //
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_ExecutionItem_c1da::__size(&raw const (*this).__layout_)
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_77d9::__size(&raw const (*this).__layout_) }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_f39e::__size(&raw const (*this).__layout_) }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_fd03::__size(&raw const (*this).__layout_) }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_a774::__size(&raw const (*this).__layout_) }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_e631::__size(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_7820::__size(&raw const (*this).__layout_) }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_BundlePart_allocator_BundlePart::__size(&raw const (*this).__layout_)
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_4ddb::__size(&raw const (*this).__layout_) }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_4fcc::__size(&raw const (*this).__layout_) }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_Realm_allocator_Realm::__size(&raw const (*this).__layout_)
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_ExecutionItem_c1da::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_77d9::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_f39e::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_fd03::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_a774::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_e631::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_7820::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_BundlePart_allocator_BundlePart::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_4ddb::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_4fcc::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_Realm_allocator_Realm::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_ExecutionItem_c1da::__empty(&raw const (*this).__layout_)
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_77d9::__empty(&raw const (*this).__layout_) }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_fd03::__empty(&raw const (*this).__layout_) }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_a774::__empty(&raw const (*this).__layout_) }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_e631::__empty(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_7820::__empty(&raw const (*this).__layout_) }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_BundlePart_allocator_BundlePart::__empty(&raw const (*this).__layout_)
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_4ddb::__empty(&raw const (*this).__layout_) }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_4fcc::__empty(&raw const (*this).__layout_) }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_Realm_allocator_Realm::__empty(&raw const (*this).__layout_)
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_ExecutionItem::max_size_allocator_ExecutionItem_0(
            *__vector_layout_ExecutionItem_c1da::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_1eb9::max_size_369f(*__vector_layout_77d9::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_f8da::max_size_d55a(*__vector_layout_f39e::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_9496::max_size_88a6(*__vector_layout_fd03::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_7474::max_size_ce00(*__vector_layout_a774::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_706b::max_size_6c25(*__vector_layout_e631::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_81c8::max_size_3492(*__vector_layout_7820::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_BundlePart::max_size_allocator_BundlePart_0(
            *__vector_layout_BundlePart_allocator_BundlePart::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_5125::max_size_98e5(*__vector_layout_4ddb::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_be4d::max_size_6535(*__vector_layout_4fcc::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_Realm::max_size_allocator_Realm_0(
            *__vector_layout_Realm_allocator_Realm::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    //
    // element access
    //
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut shared_ptr_AsyncHooksWrap {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_a774::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut tuple_Global_Promise_67ea {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_e631::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut unique_ptr_SerializationData {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_7820::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Global_SharedArrayBuffer {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_4ddb::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Global_WasmModuleObject {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_4fcc::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Realm {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_Realm_allocator_Realm::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const __Cr_shared_ptr_BackingStore_e6e27 {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        __vector_layout_66e9::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_CompiledWasmModule {
    #[inline]
    pub unsafe fn at_const(this: *const Self, __n: usize) -> *const CompiledWasmModule {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        __vector_layout_0198::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut TryExecuteBundle_ExecutionItem {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut __map_iterator_fbf0 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut pair_Global_String__Global_Module {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut shared_ptr_AsyncHooksWrap {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut tuple_Global_Promise_67ea {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut unique_ptr_SerializationData {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut BundlePart {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Global_SharedArrayBuffer {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Global_WasmModuleObject {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Realm {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const __map_iterator_fbf0) { Self::emplace_back_4b25(this, __x); }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut TryExecuteBundle_ExecutionItem) {
        Self::emplace_back_ExecutionItem(this, __x);
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut shared_ptr_AsyncHooksWrap) {
        Self::emplace_back_shared_ptr_AsyncHooksWrap(this, __x);
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut unique_ptr_SerializationData) {
        Self::emplace_back_unique_ptr_SerializationData(this, __x);
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut BundlePart) { Self::emplace_back_BundlePart(this, __x); }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_ExecutionItem(
        this: *mut Self,
        __args: *mut TryExecuteBundle_ExecutionItem,
    ) {
        let mut tx = vector_ExecutionItem__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_ExecutionItem::construct_ExecutionItem_ExecutionItem_0(
            *__vector_layout_ExecutionItem_c1da::__alloc(&raw mut (*this).__layout_),
            __to_address_ExecutionItem(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_ecb9(this: *mut Self, __args: *const __map_iterator_fbf0) {
        let mut tx = vector_3d68__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_1eb9::construct_5b3f(
            *__vector_layout_77d9::__alloc(&raw mut (*this).__layout_),
            __to_address_2844(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Global_String__Global_Module(
        this: *mut Self,
        __args: *mut Global_String_,
        __args_2: *mut Global_Module,
    ) {
        let mut tx = vector_85a0__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_9496::construct_fde1(
            *__vector_layout_fd03::__alloc(&raw mut (*this).__layout_),
            __to_address_d4de(tx.__pos_),
            __args,
            __args_2,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_shared_ptr_AsyncHooksWrap(
        this: *mut Self,
        __args: *mut shared_ptr_AsyncHooksWrap,
    ) {
        let mut tx = vector_shared_ptr_AsyncHooksWrap__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_7474::construct_d72f(
            *__vector_layout_a774::__alloc(&raw mut (*this).__layout_),
            __to_address_shared_ptr_AsyncHooksWrap(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr___emplace_back_assume_capacity_string_ref_string_ref_473_736ba(
        this: *mut Self,
        __args: *mut string,
    ) {
        let mut tx = vector_string__ConstructTransaction::__Cr_new_vector_string_ref_usize_58953(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(*__vector_layout_string_allocator_string::__Cr___alloc_24f59(&raw mut (*this).__layout_), __to_address_string(tx.__pos_), __args);
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Global_Promise_2628(
        this: *mut Self,
        __args: *mut Global_Promise,
        __args_2: *mut Global_Message,
        __args_3: *mut Global_Value,
    ) {
        let mut tx = vector_3df2__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_706b::construct_4045(
            *__vector_layout_e631::__alloc(&raw mut (*this).__layout_),
            __to_address_49cd(tx.__pos_),
            __args,
            __args_2,
            __args_3,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_unique_ptr_SerializationData(
        this: *mut Self,
        __args: *mut unique_ptr_SerializationData,
    ) {
        let mut tx = vector_unique_ptr_SerializationData__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_81c8::construct_83a0(
            *__vector_layout_7820::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_SerializationData(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_BundlePart(this: *mut Self, __args: *mut BundlePart) {
        let mut tx = vector_BundlePart__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_BundlePart::construct_BundlePart_BundlePart_0(
            *__vector_layout_BundlePart_allocator_BundlePart::__alloc(&raw mut (*this).__layout_),
            __to_address_BundlePart(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Global_ArrayBuffer {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Isolate_ptr_ref_e8a2(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_ArrayBuffer,
    ) {
        let mut tx = vector_Global_ArrayBuffer__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Global_ArrayBuffer::construct_97ff(
            *__vector_layout_fd44::__alloc(&raw mut (*this).__layout_),
            __to_address_Global_ArrayBuffer(tx.__pos_),
            *__args,
            *__args_2,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Isolate_ptr_ref_7418(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_SharedArrayBuffer,
    ) {
        let mut tx = vector_Global_SharedArrayBuffer__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_5125::construct_b692(
            *__vector_layout_4ddb::__alloc(&raw mut (*this).__layout_),
            __to_address_Global_SharedArrayBuffer(tx.__pos_),
            *__args,
            *__args_2,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Isolate_ptr_ref_e62f(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_WasmModuleObject,
    ) {
        let mut tx = vector_Global_WasmModuleObject__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_be4d::construct_26af(
            *__vector_layout_4fcc::__alloc(&raw mut (*this).__layout_),
            __to_address_Global_WasmModuleObject(tx.__pos_),
            *__args,
            *__args_2,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Isolate_ptr_ref_b5d9(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *const Global_Context,
    ) {
        let mut tx = vector_Realm__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Realm::construct_Realm_bc8c(
            *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
            __to_address_Realm(tx.__pos_),
            *__args,
            __args_2,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Isolate_ptr_ref_b357(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_Context,
    ) {
        let mut tx = vector_Realm__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Realm::construct_Realm_7a42(
            *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
            __to_address_Realm(tx.__pos_),
            *__args,
            *__args_2,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_ExecutionItem_c1da::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_77d9::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_f39e::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_fd03::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_a774::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_e631::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_7820::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_BundlePart_allocator_BundlePart::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_4ddb::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_4fcc::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_Realm_allocator_Realm::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_5428(__vector_layout_f39e::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_f39e::__set_layout(&raw mut (*this).__layout_, allocation.ptr, 0, allocation.count);
    }
}

impl __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_c644(__vector_layout_66e9::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_66e9::__set_layout(&raw mut (*this).__layout_, allocation.ptr, 0, allocation.count);
    }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn __init_with_size_a32b(
        this: *mut Self,
        __first: __hash_map_iterator_a77a,
        __last: __hash_map_iterator_a77a,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_ec0bb);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a5ee6(
            &raw mut guard,
            vector_pair_string_Counter_ptr___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_5e2f(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_ec0bb::__complete(&raw mut guard);
    }
}

impl __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline]
    pub unsafe fn __init_with_size_9374(
        this: *mut Self,
        __first: *const __Cr_shared_ptr_BackingStore_e6e27,
        __last: *const __Cr_shared_ptr_BackingStore_e6e27,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_365ae);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ccd00(
            &raw mut guard,
            __Cr_vector_shared_ptr_BackingStore___destroy_vector_b4447::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_796e(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_365ae::__complete(&raw mut guard);
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut TryExecuteBundle_ExecutionItem,
    ) -> __wrap_iter_ExecutionItem_ptr {
        __wrap_iter_ExecutionItem_ptr::new(__p)
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut __map_iterator_fbf0) -> __wrap_iter_b26b {
        __wrap_iter_b26b::new(__p)
    }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut pair_string_Counter_ptr,
    ) -> __wrap_iter_pair_string_Counter_ptr_ptr {
        __wrap_iter_pair_string_Counter_ptr_ptr::new(__p)
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut pair_Global_String__Global_Module) -> __wrap_iter_073e {
        __wrap_iter_073e::new(__p)
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut shared_ptr_AsyncHooksWrap,
    ) -> __wrap_iter_shared_ptr_AsyncHooksWrap_ptr {
        __wrap_iter_shared_ptr_AsyncHooksWrap_ptr::new(__p)
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut tuple_Global_Promise_67ea) -> __wrap_iter_6365 {
        __wrap_iter_6365::new(__p)
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut unique_ptr_SerializationData,
    ) -> __wrap_iter_unique_ptr_SerializationData_ptr {
        __wrap_iter_unique_ptr_SerializationData_ptr::new(__p)
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut BundlePart) -> __wrap_iter_BundlePart_ptr {
        __wrap_iter_BundlePart_ptr::new(__p)
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut Global_SharedArrayBuffer,
    ) -> __wrap_iter_Global_SharedArrayBuffer_ptr {
        __wrap_iter_Global_SharedArrayBuffer_ptr::new(__p)
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut Global_WasmModuleObject,
    ) -> __wrap_iter_Global_WasmModuleObject_ptr {
        __wrap_iter_Global_WasmModuleObject_ptr::new(__p)
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut Realm) -> __wrap_iter_Realm_ptr {
        __wrap_iter_Realm_ptr::new(__p)
    }
}

impl __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const __Cr_shared_ptr_BackingStore_e6e27,
    ) -> __wrap_iter_7663 {
        __wrap_iter_7663::new(__p)
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __p: *const tuple_Global_Promise_67ea) -> __wrap_iter_e6a0 {
        __wrap_iter_e6a0::new(__p)
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __p: *const unique_ptr_SerializationData) -> __wrap_iter_9936 {
        __wrap_iter_9936::new(__p)
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut tuple_Global_Promise_67ea) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_SerializationData) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ExecutionItem__ConstructTransaction {
    pub __v_: *mut vector_ExecutionItem,
    pub __pos_: *mut TryExecuteBundle_ExecutionItem,
    pub __new_end_: *const TryExecuteBundle_ExecutionItem,
}

impl rt::Destroy for vector_ExecutionItem__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ExecutionItem__ConstructTransaction) {
        vector_ExecutionItem__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_3d68__ConstructTransaction {
    pub __v_: *mut vector_3d68,
    pub __pos_: *mut __map_iterator_fbf0,
    pub __new_end_: *const __map_iterator_fbf0,
}

impl rt::Destroy for vector_3d68__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_3d68__ConstructTransaction) { vector_3d68__ConstructTransaction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_string_Counter_ptr__ConstructTransaction {
    pub __v_: *mut vector_pair_string_Counter_ptr,
    pub __pos_: *mut pair_string_Counter_ptr,
    pub __new_end_: *const pair_string_Counter_ptr,
}

impl rt::Destroy for vector_pair_string_Counter_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_Counter_ptr__ConstructTransaction) {
        vector_pair_string_Counter_ptr__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_85a0__ConstructTransaction {
    pub __v_: *mut vector_85a0,
    pub __pos_: *mut pair_Global_String__Global_Module,
    pub __new_end_: *const pair_Global_String__Global_Module,
}

impl rt::Destroy for vector_85a0__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_85a0__ConstructTransaction) { vector_85a0__ConstructTransaction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_shared_ptr_AsyncHooksWrap__ConstructTransaction {
    pub __v_: *mut vector_shared_ptr_AsyncHooksWrap,
    pub __pos_: *mut shared_ptr_AsyncHooksWrap,
    pub __new_end_: *const shared_ptr_AsyncHooksWrap,
}

impl rt::Destroy for vector_shared_ptr_AsyncHooksWrap__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_shared_ptr_AsyncHooksWrap__ConstructTransaction) {
        vector_shared_ptr_AsyncHooksWrap__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_3df2__ConstructTransaction {
    pub __v_: *mut vector_3df2,
    pub __pos_: *mut tuple_Global_Promise_67ea,
    pub __new_end_: *const tuple_Global_Promise_67ea,
}

impl rt::Destroy for vector_3df2__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_3df2__ConstructTransaction) { vector_3df2__ConstructTransaction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SerializationData__ConstructTransaction {
    pub __v_: *mut vector_unique_ptr_SerializationData,
    pub __pos_: *mut unique_ptr_SerializationData,
    pub __new_end_: *const unique_ptr_SerializationData,
}

impl rt::Destroy for vector_unique_ptr_SerializationData__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_SerializationData__ConstructTransaction) {
        vector_unique_ptr_SerializationData__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BundlePart__ConstructTransaction {
    pub __v_: *mut vector_BundlePart,
    pub __pos_: *mut BundlePart,
    pub __new_end_: *const BundlePart,
}

impl rt::Destroy for vector_BundlePart__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BundlePart__ConstructTransaction) {
        vector_BundlePart__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_SharedArrayBuffer__ConstructTransaction {
    pub __v_: *mut vector_Global_SharedArrayBuffer,
    pub __pos_: *mut Global_SharedArrayBuffer,
    pub __new_end_: *const Global_SharedArrayBuffer,
}

impl rt::Destroy for vector_Global_SharedArrayBuffer__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Global_SharedArrayBuffer__ConstructTransaction) {
        vector_Global_SharedArrayBuffer__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_WasmModuleObject__ConstructTransaction {
    pub __v_: *mut vector_Global_WasmModuleObject,
    pub __pos_: *mut Global_WasmModuleObject,
    pub __new_end_: *const Global_WasmModuleObject,
}

impl rt::Destroy for vector_Global_WasmModuleObject__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Global_WasmModuleObject__ConstructTransaction) {
        vector_Global_WasmModuleObject__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Realm__ConstructTransaction {
    pub __v_: *mut vector_Realm,
    pub __pos_: *mut Realm,
    pub __new_end_: *const Realm,
}

impl rt::Destroy for vector_Realm__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Realm__ConstructTransaction) { vector_Realm__ConstructTransaction::dtor(this) }
}

impl vector_ExecutionItem__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_ExecutionItem, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_ExecutionItem_c1da::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<TryExecuteBundle_ExecutionItem>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_3d68__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_3d68, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_77d9::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<__map_iterator_fbf0>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_pair_string_Counter_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_pair_string_Counter_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_f39e::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<pair_string_Counter_ptr>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_85a0__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_85a0, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_fd03::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<pair_Global_String__Global_Module>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_shared_ptr_AsyncHooksWrap__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_shared_ptr_AsyncHooksWrap, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_a774::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<shared_ptr_AsyncHooksWrap>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_3df2__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_3df2, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_e631::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<tuple_Global_Promise_67ea>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_unique_ptr_SerializationData__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_unique_ptr_SerializationData, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_7820::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<unique_ptr_SerializationData>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_BundlePart__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_BundlePart, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_BundlePart_allocator_BundlePart::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<BundlePart>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_Global_SharedArrayBuffer__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_Global_SharedArrayBuffer, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_4ddb::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<Global_SharedArrayBuffer>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_Global_WasmModuleObject__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_Global_WasmModuleObject, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_4fcc::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<Global_WasmModuleObject>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_Realm__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_Realm, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_Realm_allocator_Realm::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<Realm>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_ExecutionItem__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_ExecutionItem_c1da::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const TryExecuteBundle_ExecutionItem != (*this).__new_end_ {}
    }
}

impl vector_3d68__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_77d9::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const __map_iterator_fbf0 != (*this).__new_end_ {}
    }
}

impl vector_pair_string_Counter_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_f39e::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const pair_string_Counter_ptr != (*this).__new_end_ {}
    }
}

impl vector_85a0__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_fd03::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const pair_Global_String__Global_Module != (*this).__new_end_ {}
    }
}

impl vector_shared_ptr_AsyncHooksWrap__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_a774::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const shared_ptr_AsyncHooksWrap != (*this).__new_end_ {}
    }
}

impl vector_3df2__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_e631::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const tuple_Global_Promise_67ea != (*this).__new_end_ {}
    }
}

impl vector_unique_ptr_SerializationData__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_7820::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const unique_ptr_SerializationData != (*this).__new_end_ {}
    }
}

impl vector_BundlePart__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_BundlePart_allocator_BundlePart::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const BundlePart != (*this).__new_end_ {}
    }
}

impl vector_Global_SharedArrayBuffer__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_4ddb::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const Global_SharedArrayBuffer != (*this).__new_end_ {}
    }
}

impl vector_Global_WasmModuleObject__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_4fcc::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const Global_WasmModuleObject != (*this).__new_end_ {}
    }
}

impl vector_Realm__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_Realm_allocator_Realm::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const Realm != (*this).__new_end_ {}
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut TryExecuteBundle_ExecutionItem) {
        let mut soon_to_be_end = __vector_layout_ExecutionItem_c1da::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_ExecutionItem::destroy_ExecutionItem_0(
                *__vector_layout_ExecutionItem_c1da::__alloc(&raw mut (*this).__layout_),
                __to_address_ExecutionItem(soon_to_be_end),
            );
        }
        __vector_layout_ExecutionItem_c1da::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut __map_iterator_fbf0) {
        let mut soon_to_be_end = __vector_layout_77d9::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_77d9::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut pair_string_Counter_ptr) {
        let mut soon_to_be_end = __vector_layout_f39e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_f8da::destroy_pair_string_Counter_ptr_0(
                *__vector_layout_f39e::__alloc(&raw mut (*this).__layout_),
                __to_address_pair_string_Counter_ptr(soon_to_be_end),
            );
        }
        __vector_layout_f39e::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut pair_Global_String__Global_Module) {
        let mut soon_to_be_end = __vector_layout_fd03::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_9496::destroy_f15a(
                *__vector_layout_fd03::__alloc(&raw mut (*this).__layout_),
                __to_address_d4de(soon_to_be_end),
            );
        }
        __vector_layout_fd03::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut shared_ptr_AsyncHooksWrap) {
        let mut soon_to_be_end = __vector_layout_a774::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_7474::destroy_shared_ptr_AsyncHooksWrap_0(
                *__vector_layout_a774::__alloc(&raw mut (*this).__layout_),
                __to_address_shared_ptr_AsyncHooksWrap(soon_to_be_end),
            );
        }
        __vector_layout_a774::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut tuple_Global_Promise_67ea) {
        let mut soon_to_be_end = __vector_layout_e631::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_706b::destroy_02e5(
                *__vector_layout_e631::__alloc(&raw mut (*this).__layout_),
                __to_address_49cd(soon_to_be_end),
            );
        }
        __vector_layout_e631::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_SerializationData) {
        let mut soon_to_be_end = __vector_layout_7820::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_81c8::destroy_unique_ptr_SerializationData_0(
                *__vector_layout_7820::__alloc(&raw mut (*this).__layout_),
                __to_address_unique_ptr_SerializationData(soon_to_be_end),
            );
        }
        __vector_layout_7820::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut BundlePart) {
        let mut soon_to_be_end = __vector_layout_BundlePart_allocator_BundlePart::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_BundlePart::destroy_BundlePart_0(
                *__vector_layout_BundlePart_allocator_BundlePart::__alloc(&raw mut (*this).__layout_),
                __to_address_BundlePart(soon_to_be_end),
            );
        }
        __vector_layout_BundlePart_allocator_BundlePart::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut Global_SharedArrayBuffer) {
        let mut soon_to_be_end = __vector_layout_4ddb::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_5125::destroy_Global_SharedArrayBuffer_0(
                *__vector_layout_4ddb::__alloc(&raw mut (*this).__layout_),
                __to_address_Global_SharedArrayBuffer(soon_to_be_end),
            );
        }
        __vector_layout_4ddb::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut Global_WasmModuleObject) {
        let mut soon_to_be_end = __vector_layout_4fcc::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_be4d::destroy_Global_WasmModuleObject_0(
                *__vector_layout_4fcc::__alloc(&raw mut (*this).__layout_),
                __to_address_Global_WasmModuleObject(soon_to_be_end),
            );
        }
        __vector_layout_4fcc::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut Realm) {
        let mut soon_to_be_end = __vector_layout_Realm_allocator_Realm::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_Realm::destroy_Realm_0(
                *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
                __to_address_Realm(soon_to_be_end),
            );
        }
        __vector_layout_Realm_allocator_Realm::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(true_type));
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! { __Cr___throw_out_of_range_i8_ptr_e8486(c"vector".as_ptr()) }

    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn __add_alignment_assumption_ExecutionItem_ptr_0(
        __p: *mut TryExecuteBundle_ExecutionItem,
    ) -> *mut TryExecuteBundle_ExecutionItem {
        __p
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn __add_alignment_assumption_7d60(__p: *mut __map_iterator_fbf0) -> *mut __map_iterator_fbf0 { __p }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_pair_string_Counter_ptr_ptr_0(
        __p: *mut pair_string_Counter_ptr,
    ) -> *mut pair_string_Counter_ptr {
        __p
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn __add_alignment_assumption_fc63(
        __p: *mut pair_Global_String__Global_Module,
    ) -> *mut pair_Global_String__Global_Module {
        __p
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn __add_alignment_assumption_shared_ptr_AsyncHooksWrap_ptr_0(
        __p: *mut shared_ptr_AsyncHooksWrap,
    ) -> *mut shared_ptr_AsyncHooksWrap {
        __p
    }
}

impl __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline]
    pub unsafe fn __add_alignment_assumption_0662(
        __p: *const __Cr_shared_ptr_BackingStore_e6e27,
    ) -> *const __Cr_shared_ptr_BackingStore_e6e27 {
        __p
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn __add_alignment_assumption_c7b3(
        __p: *const tuple_Global_Promise_67ea,
    ) -> *const tuple_Global_Promise_67ea {
        __p
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_d81a(
        __p: *mut tuple_Global_Promise_67ea,
    ) -> *mut tuple_Global_Promise_67ea {
        __p
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn __add_alignment_assumption_daf2(
        __p: *const unique_ptr_SerializationData,
    ) -> *const unique_ptr_SerializationData {
        __p
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_25c7(
        __p: *mut unique_ptr_SerializationData,
    ) -> *mut unique_ptr_SerializationData {
        __p
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn __add_alignment_assumption_BundlePart_ptr_0(__p: *mut BundlePart) -> *mut BundlePart { __p }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn __add_alignment_assumption_Global_SharedArrayBuffer_ptr_0(
        __p: *mut Global_SharedArrayBuffer,
    ) -> *mut Global_SharedArrayBuffer {
        __p
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn __add_alignment_assumption_Global_WasmModuleObject_ptr_0(
        __p: *mut Global_WasmModuleObject,
    ) -> *mut Global_WasmModuleObject {
        __p
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn __add_alignment_assumption_Realm_ptr_0(__p: *mut Realm) -> *mut Realm { __p }
}

impl __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline]
    pub unsafe fn __vdeallocate(this: *mut Self) {
        if !__vector_layout_66e9::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::clear(this);
            allocator_traits_3ff8::deallocate(
                __vector_layout_66e9::__alloc(&raw mut (*this).__layout_),
                __vector_layout_66e9::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_66e9::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }
}

impl vector_ExecutionItem {
    //  Precondition:  __new_size > capacity()
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn __construct_at_end_5e2f(
        this: *mut Self,
        __first: __hash_map_iterator_a77a,
        __last: __hash_map_iterator_a77a,
        __n: usize,
    ) {
        let mut tx = vector_pair_string_Counter_ptr__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_49dd(
            __vector_layout_f39e::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl __Cr_vector_shared_ptr_BackingStore_3182a {
    #[inline]
    pub unsafe fn __construct_at_end_796e(
        this: *mut Self,
        __first: *const __Cr_shared_ptr_BackingStore_e6e27,
        __last: *const __Cr_shared_ptr_BackingStore_e6e27,
        __n: usize,
    ) {
        let mut tx = __Cr_vector_shared_ptr_BackingStore__ConstructTransaction_ed749::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_0f94(
            __vector_layout_66e9::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: true_type) {
        Self::__vdeallocate(this);
        Self::__move_assign_alloc(this, __c);
        __vector_layout_66e9::__move_assign_without_allocator(&raw mut (*this).__layout_, &raw mut (*__c).__layout_);
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_ExecutionItem(
        this: *mut Self,
        __args: *mut TryExecuteBundle_ExecutionItem,
    ) -> *mut TryExecuteBundle_ExecutionItem {
        let mut v = rt::room!(__split_buffer_ExecutionItem_a971);
        __split_buffer_ExecutionItem_a971::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ExecutionItem_c1da::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5f7f::end(&raw mut v.base);
        allocator_traits_allocator_ExecutionItem::construct_ExecutionItem_ExecutionItem_0(
            *__vector_layout_ExecutionItem_c1da::__alloc(&raw mut (*this).__layout_),
            __to_address_ExecutionItem(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5f7f::__set_sentinel(&raw mut v.base, end);
        __vector_layout_ExecutionItem_c1da::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_cde6(
        this: *mut Self,
        __args: *const __map_iterator_fbf0,
    ) -> *mut __map_iterator_fbf0 {
        let mut v = rt::room!(__split_buffer_9a72);
        __split_buffer_9a72::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_77d9::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_88ca::end(&raw mut v.base);
        allocator_traits_1eb9::construct_5b3f(
            *__vector_layout_77d9::__alloc(&raw mut (*this).__layout_),
            __to_address_2844(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_88ca::__set_sentinel(&raw mut v.base, end);
        __vector_layout_77d9::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Global_String__Global_Module(
        this: *mut Self,
        __args: *mut Global_String_,
        __args_2: *mut Global_Module,
    ) -> *mut pair_Global_String__Global_Module {
        let mut v = rt::room!(__split_buffer_73f6);
        __split_buffer_73f6::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fd03::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_89b6::end(&raw mut v.base);
        allocator_traits_9496::construct_fde1(
            *__vector_layout_fd03::__alloc(&raw mut (*this).__layout_),
            __to_address_d4de(end),
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_89b6::__set_sentinel(&raw mut v.base, end);
        __vector_layout_fd03::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_shared_ptr_AsyncHooksWrap(
        this: *mut Self,
        __args: *mut shared_ptr_AsyncHooksWrap,
    ) -> *mut shared_ptr_AsyncHooksWrap {
        let mut v = rt::room!(__split_buffer_bb6f);
        __split_buffer_bb6f::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_a774::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_86a2::end(&raw mut v.base);
        allocator_traits_7474::construct_d72f(
            *__vector_layout_a774::__alloc(&raw mut (*this).__layout_),
            __to_address_shared_ptr_AsyncHooksWrap(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_86a2::__set_sentinel(&raw mut v.base, end);
        __vector_layout_a774::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr___emplace_back_slow_path_string_ref_string_ref_1053_b60db(
        this: *mut Self,
        __args: *mut string,
    ) -> *mut string {
        let mut v = rt::room!(__split_buffer_string_a8b6);
        __split_buffer_string_a8b6::__Cr_ctor_usize_usize_allocator_string_ref_d9c59(
            &raw mut v,
            Self::__Cr___recommend_usize_const_290f5(this, Self::__Cr_size_const_b1cb9(this).wrapping_add(1)),
            Self::__Cr_size_const_b1cb9(this),
            *__vector_layout_string_allocator_string::__Cr___alloc_24f59(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fe78::__Cr_end_73f61(&raw mut v.base);
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(*__vector_layout_string_allocator_string::__Cr___alloc_24f59(&raw mut (*this).__layout_), __to_address_string(end), __args);
        end = end.add(1);
        __split_buffer_size_layout_fe78::__Cr___set_sentinel_string_ptr_babc2(&raw mut v.base, end);
        __vector_layout_string_allocator_string::__Cr___relocate___split_buffer_string_a8b6_ref_7ac0a(
            &raw mut (*this).__layout_,
            &raw mut v,
        );
        end
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Global_Promise_3303(
        this: *mut Self,
        __args: *mut Global_Promise,
        __args_2: *mut Global_Message,
        __args_3: *mut Global_Value,
    ) -> *mut tuple_Global_Promise_67ea {
        let mut v = rt::room!(__split_buffer_8eb6);
        __split_buffer_8eb6::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_e631::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7a5a::end(&raw mut v.base);
        allocator_traits_706b::construct_4045(
            *__vector_layout_e631::__alloc(&raw mut (*this).__layout_),
            __to_address_49cd(end),
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_7a5a::__set_sentinel(&raw mut v.base, end);
        __vector_layout_e631::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_unique_ptr_SerializationData(
        this: *mut Self,
        __args: *mut unique_ptr_SerializationData,
    ) -> *mut unique_ptr_SerializationData {
        let mut v = rt::room!(__split_buffer_9396);
        __split_buffer_9396::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_7820::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_03ac::end(&raw mut v.base);
        allocator_traits_81c8::construct_83a0(
            *__vector_layout_7820::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_SerializationData(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_03ac::__set_sentinel(&raw mut v.base, end);
        __vector_layout_7820::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_BundlePart(this: *mut Self, __args: *mut BundlePart) -> *mut BundlePart {
        let mut v = rt::room!(__split_buffer_BundlePart_8f49);
        __split_buffer_BundlePart_8f49::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_BundlePart_allocator_BundlePart::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a3cf::end(&raw mut v.base);
        allocator_traits_allocator_BundlePart::construct_BundlePart_BundlePart_0(
            *__vector_layout_BundlePart_allocator_BundlePart::__alloc(&raw mut (*this).__layout_),
            __to_address_BundlePart(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a3cf::__set_sentinel(&raw mut v.base, end);
        __vector_layout_BundlePart_allocator_BundlePart::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_Global_ArrayBuffer {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_dd69(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_ArrayBuffer,
    ) -> *mut Global_ArrayBuffer {
        let mut v = rt::room!(__split_buffer_97bf);
        __split_buffer_97bf::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fd44::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_86cf::end(&raw mut v.base);
        allocator_traits_allocator_Global_ArrayBuffer::construct_97ff(
            *__vector_layout_fd44::__alloc(&raw mut (*this).__layout_),
            __to_address_Global_ArrayBuffer(end),
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_86cf::__set_sentinel(&raw mut v.base, end);
        __vector_layout_fd44::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_c2e8(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_SharedArrayBuffer,
    ) -> *mut Global_SharedArrayBuffer {
        let mut v = rt::room!(__split_buffer_b4b0);
        __split_buffer_b4b0::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_4ddb::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4337::end(&raw mut v.base);
        allocator_traits_5125::construct_b692(
            *__vector_layout_4ddb::__alloc(&raw mut (*this).__layout_),
            __to_address_Global_SharedArrayBuffer(end),
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_4337::__set_sentinel(&raw mut v.base, end);
        __vector_layout_4ddb::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_6698(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_WasmModuleObject,
    ) -> *mut Global_WasmModuleObject {
        let mut v = rt::room!(__split_buffer_28b4);
        __split_buffer_28b4::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_4fcc::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_6982::end(&raw mut v.base);
        allocator_traits_be4d::construct_26af(
            *__vector_layout_4fcc::__alloc(&raw mut (*this).__layout_),
            __to_address_Global_WasmModuleObject(end),
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_6982::__set_sentinel(&raw mut v.base, end);
        __vector_layout_4fcc::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_46ae(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *const Global_Context,
    ) -> *mut Realm {
        let mut v = rt::room!(__split_buffer_Realm_9483);
        __split_buffer_Realm_9483::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d764::end(&raw mut v.base);
        allocator_traits_allocator_Realm::construct_Realm_bc8c(
            *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
            __to_address_Realm(end),
            *__args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_d764::__set_sentinel(&raw mut v.base, end);
        __vector_layout_Realm_allocator_Realm::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_9c9b(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_Context,
    ) -> *mut Realm {
        let mut v = rt::room!(__split_buffer_Realm_9483);
        __split_buffer_Realm_9483::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d764::end(&raw mut v.base);
        allocator_traits_allocator_Realm::construct_Realm_7a42(
            *__vector_layout_Realm_allocator_Realm::__alloc(&raw mut (*this).__layout_),
            __to_address_Realm(end),
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_d764::__set_sentinel(&raw mut v.base, end);
        __vector_layout_Realm_allocator_Realm::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

// This makes the compiler inline `__else()` if `__cond` is known to be false. Currently LLVM doesn't do that without
// the `__builtin_constant_p`, since it considers `__else` unlikely even through it's known to be run.
// See https://llvm.org/PR154292
#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_9c2db(
    __cond: bool,
    __if: vector_ExecutionItem_emplace_back_ExecutionItem_Lambda_1088,
    __else: vector_ExecutionItem_emplace_back_ExecutionItem_Lambda_1092,
) {
    if __cond {
        vector_ExecutionItem_emplace_back_ExecutionItem_Lambda_1088::call(&raw const __if);
    } else {
        vector_ExecutionItem_emplace_back_ExecutionItem_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_725d2(
    __cond: bool,
    __if: vector_BundlePart_emplace_back_BundlePart_Lambda_1088,
    __else: vector_BundlePart_emplace_back_BundlePart_Lambda_1092,
) {
    if __cond {
        vector_BundlePart_emplace_back_BundlePart_Lambda_1088::call(&raw const __if);
    } else {
        vector_BundlePart_emplace_back_BundlePart_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_43141(
    __cond: bool,
    __if: vector_unique_ptr_SerializationData_emplace_back_unique_ptr_SerializationData_Lambda_1088,
    __else: vector_unique_ptr_SerializationData_emplace_back_unique_ptr_SerializationData_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_SerializationData_emplace_back_unique_ptr_SerializationData_Lambda_1088::call(
            &raw const __if,
        );
    } else {
        vector_unique_ptr_SerializationData_emplace_back_unique_ptr_SerializationData_Lambda_1092::call(
            &raw const __else,
        );
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2f1ed(
    __cond: bool,
    __if: vector_85a0_emplace_back_Global_String__Global_Module_Lambda_1088,
    __else: vector_85a0_emplace_back_Global_String__Global_Module_Lambda_1092,
) {
    if __cond {
        vector_85a0_emplace_back_Global_String__Global_Module_Lambda_1088::call(&raw const __if);
    } else {
        vector_85a0_emplace_back_Global_String__Global_Module_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f86d2(
    __cond: bool,
    __if: vector_Realm_emplace_back_Isolate_ptr_ref_72fe_Lambda_1088,
    __else: vector_Realm_emplace_back_Isolate_ptr_ref_72fe_Lambda_1092,
) {
    if __cond {
        vector_Realm_emplace_back_Isolate_ptr_ref_72fe_Lambda_1088::call(&raw const __if);
    } else {
        vector_Realm_emplace_back_Isolate_ptr_ref_72fe_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_bdbef(
    __cond: bool,
    __if: vector_shared_ptr_AsyncHooksWrap_emplace_back_shared_ptr_AsyncHooksWrap_Lambda_1088,
    __else: vector_shared_ptr_AsyncHooksWrap_emplace_back_shared_ptr_AsyncHooksWrap_Lambda_1092,
) {
    if __cond {
        vector_shared_ptr_AsyncHooksWrap_emplace_back_shared_ptr_AsyncHooksWrap_Lambda_1088::call(&raw const __if);
    } else {
        vector_shared_ptr_AsyncHooksWrap_emplace_back_shared_ptr_AsyncHooksWrap_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_836b1(
    __cond: bool,
    __if: vector_Global_SharedArrayBuffer_emplace_back_Isolate_ptr_ref_9da1_Lambda_1088,
    __else: vector_Global_SharedArrayBuffer_emplace_back_Isolate_ptr_ref_9da1_Lambda_1092,
) {
    if __cond {
        vector_Global_SharedArrayBuffer_emplace_back_Isolate_ptr_ref_9da1_Lambda_1088::call(&raw const __if);
    } else {
        vector_Global_SharedArrayBuffer_emplace_back_Isolate_ptr_ref_9da1_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a6a8d(
    __cond: bool,
    __if: vector_Realm_emplace_back_Isolate_ptr_ref_85c8_Lambda_1088,
    __else: vector_Realm_emplace_back_Isolate_ptr_ref_85c8_Lambda_1092,
) {
    if __cond {
        vector_Realm_emplace_back_Isolate_ptr_ref_85c8_Lambda_1088::call(&raw const __if);
    } else {
        vector_Realm_emplace_back_Isolate_ptr_ref_85c8_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2c121(
    __cond: bool,
    __if: vector_3d68_emplace_back_4b25_Lambda_1088,
    __else: vector_3d68_emplace_back_4b25_Lambda_1092,
) {
    if __cond {
        vector_3d68_emplace_back_4b25_Lambda_1088::call(&raw const __if);
    } else {
        vector_3d68_emplace_back_4b25_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_463ca(
    __cond: bool,
    __if: vector_3df2_emplace_back_Global_Promise_8a7a_Lambda_1088,
    __else: vector_3df2_emplace_back_Global_Promise_8a7a_Lambda_1092,
) {
    if __cond {
        vector_3df2_emplace_back_Global_Promise_8a7a_Lambda_1088::call(&raw const __if);
    } else {
        vector_3df2_emplace_back_Global_Promise_8a7a_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_792a6(
    __cond: bool,
    __if: vector_string_emplace_back_string_ref_Lambda_1088,
    __else: vector_string_emplace_back_string_ref_Lambda_1092,
) {
    if __cond {
        vector_string_emplace_back_string_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_string_emplace_back_string_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_e50d8(
    __cond: bool,
    __if: vector_Global_WasmModuleObject_emplace_back_Isolate_ptr_ref_e5fa_Lambda_1088,
    __else: vector_Global_WasmModuleObject_emplace_back_Isolate_ptr_ref_e5fa_Lambda_1092,
) {
    if __cond {
        vector_Global_WasmModuleObject_emplace_back_Isolate_ptr_ref_e5fa_Lambda_1088::call(&raw const __if);
    } else {
        vector_Global_WasmModuleObject_emplace_back_Isolate_ptr_ref_e5fa_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_58f33(
    __cond: bool,
    __if: vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_e6c0_Lambda_1088,
    __else: vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_e6c0_Lambda_1092,
) {
    if __cond {
        vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_e6c0_Lambda_1088::call(&raw const __if);
    } else {
        vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_e6c0_Lambda_1092::call(&raw const __else);
    }
}

impl vector_ExecutionItem {
    #[inline]
    pub unsafe fn emplace_back_ExecutionItem(
        this: *mut Self,
        __args: *mut TryExecuteBundle_ExecutionItem,
    ) -> *mut TryExecuteBundle_ExecutionItem {
        let mut end = __vector_layout_ExecutionItem_c1da::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_9c2db(
            Self::size(this) != Self::capacity(this),
            vector_ExecutionItem_emplace_back_ExecutionItem_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_ExecutionItem_emplace_back_ExecutionItem_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_ExecutionItem_c1da::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_3d68 {
    #[inline]
    pub unsafe fn emplace_back_4b25(this: *mut Self, __args: *const __map_iterator_fbf0) -> *mut __map_iterator_fbf0 {
        let mut end = __vector_layout_77d9::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2c121(
            Self::size(this) != Self::capacity(this),
            vector_3d68_emplace_back_4b25_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_3d68_emplace_back_4b25_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_77d9::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_85a0 {
    #[inline]
    pub unsafe fn emplace_back_Global_String__Global_Module(
        this: *mut Self,
        __args: *mut Global_String_,
        __args_2: *mut Global_Module,
    ) -> *mut pair_Global_String__Global_Module {
        let mut end = __vector_layout_fd03::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2f1ed(
            Self::size(this) != Self::capacity(this),
            vector_85a0_emplace_back_Global_String__Global_Module_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                this_: this,
                __end: &raw mut end,
            },
            vector_85a0_emplace_back_Global_String__Global_Module_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                this_: this,
            },
        );
        __vector_layout_fd03::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn emplace_back_shared_ptr_AsyncHooksWrap(
        this: *mut Self,
        __args: *mut shared_ptr_AsyncHooksWrap,
    ) -> *mut shared_ptr_AsyncHooksWrap {
        let mut end = __vector_layout_a774::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_bdbef(
            Self::size(this) != Self::capacity(this),
            vector_shared_ptr_AsyncHooksWrap_emplace_back_shared_ptr_AsyncHooksWrap_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_shared_ptr_AsyncHooksWrap_emplace_back_shared_ptr_AsyncHooksWrap_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_a774::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_emplace_back_string_ref_string_ref_1084_90317(
        this: *mut Self,
        __args: *mut string,
    ) -> *mut string {
        let mut end = __vector_layout_string_allocator_string::__Cr___end_ptr_8199f(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_792a6(
            Self::__Cr_size_const_b1cb9(this) != Self::__Cr_capacity_const_e1e9f(this),
            vector_string_emplace_back_string_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_string_emplace_back_string_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_string_allocator_string::__Cr___set_bound_using_pointer_string_ptr_4f9c0(
            &raw mut (*this).__layout_,
            end,
        );
        Self::__Cr_back_2cbb6(this)
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn emplace_back_Global_Promise_8a7a(
        this: *mut Self,
        __args: *mut Global_Promise,
        __args_2: *mut Global_Message,
        __args_3: *mut Global_Value,
    ) -> *mut tuple_Global_Promise_67ea {
        let mut end = __vector_layout_e631::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_463ca(
            Self::size(this) != Self::capacity(this),
            vector_3df2_emplace_back_Global_Promise_8a7a_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                __args_2: __args_3,
                this_: this,
                __end: &raw mut end,
            },
            vector_3df2_emplace_back_Global_Promise_8a7a_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                __args_3,
                this_: this,
            },
        );
        __vector_layout_e631::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn emplace_back_unique_ptr_SerializationData(
        this: *mut Self,
        __args: *mut unique_ptr_SerializationData,
    ) -> *mut unique_ptr_SerializationData {
        let mut end = __vector_layout_7820::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_43141(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_SerializationData_emplace_back_unique_ptr_SerializationData_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_SerializationData_emplace_back_unique_ptr_SerializationData_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_7820::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_BundlePart {
    #[inline]
    pub unsafe fn emplace_back_BundlePart(this: *mut Self, __args: *mut BundlePart) -> *mut BundlePart {
        let mut end = __vector_layout_BundlePart_allocator_BundlePart::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_725d2(
            Self::size(this) != Self::capacity(this),
            vector_BundlePart_emplace_back_BundlePart_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_BundlePart_emplace_back_BundlePart_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_BundlePart_allocator_BundlePart::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Global_ArrayBuffer {
    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_e6c0(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_ArrayBuffer,
    ) -> *mut Global_ArrayBuffer {
        let mut end = __vector_layout_fd44::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_58f33(
            Self::size(this) != Self::capacity(this),
            vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_e6c0_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                this_: this,
                __end: &raw mut end,
            },
            vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_e6c0_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                this_: this,
            },
        );
        __vector_layout_fd44::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_9da1(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_SharedArrayBuffer,
    ) -> *mut Global_SharedArrayBuffer {
        let mut end = __vector_layout_4ddb::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_836b1(
            Self::size(this) != Self::capacity(this),
            vector_Global_SharedArrayBuffer_emplace_back_Isolate_ptr_ref_9da1_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                this_: this,
                __end: &raw mut end,
            },
            vector_Global_SharedArrayBuffer_emplace_back_Isolate_ptr_ref_9da1_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                this_: this,
            },
        );
        __vector_layout_4ddb::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_e5fa(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_WasmModuleObject,
    ) -> *mut Global_WasmModuleObject {
        let mut end = __vector_layout_4fcc::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_e50d8(
            Self::size(this) != Self::capacity(this),
            vector_Global_WasmModuleObject_emplace_back_Isolate_ptr_ref_e5fa_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                this_: this,
                __end: &raw mut end,
            },
            vector_Global_WasmModuleObject_emplace_back_Isolate_ptr_ref_e5fa_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                this_: this,
            },
        );
        __vector_layout_4fcc::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Realm {
    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_72fe(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *const Global_Context,
    ) -> *mut Realm {
        let mut end = __vector_layout_Realm_allocator_Realm::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f86d2(
            Self::size(this) != Self::capacity(this),
            vector_Realm_emplace_back_Isolate_ptr_ref_72fe_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                this_: this,
                __end: &raw mut end,
            },
            vector_Realm_emplace_back_Isolate_ptr_ref_72fe_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                this_: this,
            },
        );
        __vector_layout_Realm_allocator_Realm::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }

    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_85c8(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_Context,
    ) -> *mut Realm {
        let mut end = __vector_layout_Realm_allocator_Realm::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a6a8d(
            Self::size(this) != Self::capacity(this),
            vector_Realm_emplace_back_Isolate_ptr_ref_85c8_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                this_: this,
                __end: &raw mut end,
            },
            vector_Realm_emplace_back_Isolate_ptr_ref_85c8_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                this_: this,
            },
        );
        __vector_layout_Realm_allocator_Realm::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_3d68_emplace_back_4b25_Lambda_1088 {
    pub __args: *const __map_iterator_fbf0,
    pub this_: *mut vector_3d68,
    pub __end: *mut *mut __map_iterator_fbf0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BundlePart_emplace_back_BundlePart_Lambda_1088 {
    pub __args: *mut BundlePart,
    pub this_: *mut vector_BundlePart,
    pub __end: *mut *mut BundlePart,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_shared_ptr_AsyncHooksWrap_emplace_back_shared_ptr_AsyncHooksWrap_Lambda_1088 {
    pub __args: *mut shared_ptr_AsyncHooksWrap,
    pub this_: *mut vector_shared_ptr_AsyncHooksWrap,
    pub __end: *mut *mut shared_ptr_AsyncHooksWrap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SerializationData_emplace_back_unique_ptr_SerializationData_Lambda_1088 {
    pub __args: *mut unique_ptr_SerializationData,
    pub this_: *mut vector_unique_ptr_SerializationData,
    pub __end: *mut *mut unique_ptr_SerializationData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ExecutionItem_emplace_back_ExecutionItem_Lambda_1088 {
    pub __args: *mut TryExecuteBundle_ExecutionItem,
    pub this_: *mut vector_ExecutionItem,
    pub __end: *mut *mut TryExecuteBundle_ExecutionItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_string_emplace_back_string_ref_Lambda_1088 {
    pub __args: *mut string,
    pub this_: *mut vector_string,
    pub __end: *mut *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_3df2_emplace_back_Global_Promise_8a7a_Lambda_1088 {
    pub __args_0: *mut Global_Promise,
    pub __args_1: *mut Global_Message,
    pub __args_2: *mut Global_Value,
    pub this_: *mut vector_3df2,
    pub __end: *mut *mut tuple_Global_Promise_67ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_85a0_emplace_back_Global_String__Global_Module_Lambda_1088 {
    pub __args_0: *mut Global_String_,
    pub __args_1: *mut Global_Module,
    pub this_: *mut vector_85a0,
    pub __end: *mut *mut pair_Global_String__Global_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Realm_emplace_back_Isolate_ptr_ref_72fe_Lambda_1088 {
    pub __args_0: *mut *mut Isolate,
    pub __args_1: *const Global_Context,
    pub this_: *mut vector_Realm,
    pub __end: *mut *mut Realm,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_WasmModuleObject_emplace_back_Isolate_ptr_ref_e5fa_Lambda_1088 {
    pub __args_0: *mut *mut Isolate,
    pub __args_1: *mut Local_WasmModuleObject,
    pub this_: *mut vector_Global_WasmModuleObject,
    pub __end: *mut *mut Global_WasmModuleObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_SharedArrayBuffer_emplace_back_Isolate_ptr_ref_9da1_Lambda_1088 {
    pub __args_0: *mut *mut Isolate,
    pub __args_1: *mut Local_SharedArrayBuffer,
    pub this_: *mut vector_Global_SharedArrayBuffer,
    pub __end: *mut *mut Global_SharedArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_e6c0_Lambda_1088 {
    pub __args_0: *mut *mut Isolate,
    pub __args_1: *mut Local_ArrayBuffer,
    pub this_: *mut vector_Global_ArrayBuffer,
    pub __end: *mut *mut Global_ArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Realm_emplace_back_Isolate_ptr_ref_85c8_Lambda_1088 {
    pub __args_0: *mut *mut Isolate,
    pub __args_1: *mut Local_Context,
    pub this_: *mut vector_Realm,
    pub __end: *mut *mut Realm,
}

impl vector_ExecutionItem_emplace_back_ExecutionItem_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_ExecutionItem::__emplace_back_assume_capacity_ExecutionItem((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_3d68_emplace_back_4b25_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_3d68::__emplace_back_assume_capacity_ecb9((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_85a0_emplace_back_Global_String__Global_Module_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_85a0::__emplace_back_assume_capacity_Global_String__Global_Module(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_shared_ptr_AsyncHooksWrap_emplace_back_shared_ptr_AsyncHooksWrap_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_shared_ptr_AsyncHooksWrap::__emplace_back_assume_capacity_shared_ptr_AsyncHooksWrap(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_string_emplace_back_string_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_string::__Cr___emplace_back_assume_capacity_string_ref_string_ref_473_736ba(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_3df2_emplace_back_Global_Promise_8a7a_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_3df2::__emplace_back_assume_capacity_Global_Promise_2628(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
            (*this).__args_2,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_unique_ptr_SerializationData_emplace_back_unique_ptr_SerializationData_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_SerializationData::__emplace_back_assume_capacity_unique_ptr_SerializationData(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_BundlePart_emplace_back_BundlePart_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_BundlePart::__emplace_back_assume_capacity_BundlePart((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_e6c0_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Global_ArrayBuffer::__emplace_back_assume_capacity_Isolate_ptr_ref_e8a2(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Global_SharedArrayBuffer_emplace_back_Isolate_ptr_ref_9da1_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Global_SharedArrayBuffer::__emplace_back_assume_capacity_Isolate_ptr_ref_7418(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Global_WasmModuleObject_emplace_back_Isolate_ptr_ref_e5fa_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Global_WasmModuleObject::__emplace_back_assume_capacity_Isolate_ptr_ref_e62f(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Realm_emplace_back_Isolate_ptr_ref_72fe_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Realm::__emplace_back_assume_capacity_Isolate_ptr_ref_b5d9(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Realm_emplace_back_Isolate_ptr_ref_85c8_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Realm::__emplace_back_assume_capacity_Isolate_ptr_ref_b357(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_3d68_emplace_back_4b25_Lambda_1092 {
    pub __end: *mut *mut __map_iterator_fbf0,
    pub __args: *const __map_iterator_fbf0,
    pub this_: *mut vector_3d68,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_BundlePart_emplace_back_BundlePart_Lambda_1092 {
    pub __end: *mut *mut BundlePart,
    pub __args: *mut BundlePart,
    pub this_: *mut vector_BundlePart,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_WasmModuleObject_emplace_back_Isolate_ptr_ref_e5fa_Lambda_1092 {
    pub __end: *mut *mut Global_WasmModuleObject,
    pub __args_1: *mut *mut Isolate,
    pub __args_2: *mut Local_WasmModuleObject,
    pub this_: *mut vector_Global_WasmModuleObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_shared_ptr_AsyncHooksWrap_emplace_back_shared_ptr_AsyncHooksWrap_Lambda_1092 {
    pub __end: *mut *mut shared_ptr_AsyncHooksWrap,
    pub __args: *mut shared_ptr_AsyncHooksWrap,
    pub this_: *mut vector_shared_ptr_AsyncHooksWrap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Realm_emplace_back_Isolate_ptr_ref_72fe_Lambda_1092 {
    pub __end: *mut *mut Realm,
    pub __args_1: *mut *mut Isolate,
    pub __args_2: *const Global_Context,
    pub this_: *mut vector_Realm,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Realm_emplace_back_Isolate_ptr_ref_85c8_Lambda_1092 {
    pub __end: *mut *mut Realm,
    pub __args_1: *mut *mut Isolate,
    pub __args_2: *mut Local_Context,
    pub this_: *mut vector_Realm,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SerializationData_emplace_back_unique_ptr_SerializationData_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_SerializationData,
    pub __args: *mut unique_ptr_SerializationData,
    pub this_: *mut vector_unique_ptr_SerializationData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_3df2_emplace_back_Global_Promise_8a7a_Lambda_1092 {
    pub __end: *mut *mut tuple_Global_Promise_67ea,
    pub __args_1: *mut Global_Promise,
    pub __args_2: *mut Global_Message,
    pub __args_3: *mut Global_Value,
    pub this_: *mut vector_3df2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ExecutionItem_emplace_back_ExecutionItem_Lambda_1092 {
    pub __end: *mut *mut TryExecuteBundle_ExecutionItem,
    pub __args: *mut TryExecuteBundle_ExecutionItem,
    pub this_: *mut vector_ExecutionItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_string_emplace_back_string_ref_Lambda_1092 {
    pub __end: *mut *mut string,
    pub __args: *mut string,
    pub this_: *mut vector_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_85a0_emplace_back_Global_String__Global_Module_Lambda_1092 {
    pub __end: *mut *mut pair_Global_String__Global_Module,
    pub __args_1: *mut Global_String_,
    pub __args_2: *mut Global_Module,
    pub this_: *mut vector_85a0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_e6c0_Lambda_1092 {
    pub __end: *mut *mut Global_ArrayBuffer,
    pub __args_1: *mut *mut Isolate,
    pub __args_2: *mut Local_ArrayBuffer,
    pub this_: *mut vector_Global_ArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_SharedArrayBuffer_emplace_back_Isolate_ptr_ref_9da1_Lambda_1092 {
    pub __end: *mut *mut Global_SharedArrayBuffer,
    pub __args_1: *mut *mut Isolate,
    pub __args_2: *mut Local_SharedArrayBuffer,
    pub this_: *mut vector_Global_SharedArrayBuffer,
}

impl vector_ExecutionItem_emplace_back_ExecutionItem_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_ExecutionItem::__emplace_back_slow_path_ExecutionItem((*this).this_, (*this).__args);
    }
}

impl vector_3d68_emplace_back_4b25_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_3d68::__emplace_back_slow_path_cde6((*this).this_, (*this).__args);
    }
}

impl vector_85a0_emplace_back_Global_String__Global_Module_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_85a0::__emplace_back_slow_path_Global_String__Global_Module(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
        );
    }
}

impl vector_shared_ptr_AsyncHooksWrap_emplace_back_shared_ptr_AsyncHooksWrap_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_shared_ptr_AsyncHooksWrap::__emplace_back_slow_path_shared_ptr_AsyncHooksWrap(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_string_emplace_back_string_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_string::__Cr___emplace_back_slow_path_string_ref_string_ref_1053_b60db(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_3df2_emplace_back_Global_Promise_8a7a_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_3df2::__emplace_back_slow_path_Global_Promise_3303(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
            (*this).__args_3,
        );
    }
}

impl vector_unique_ptr_SerializationData_emplace_back_unique_ptr_SerializationData_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_SerializationData::__emplace_back_slow_path_unique_ptr_SerializationData(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_BundlePart_emplace_back_BundlePart_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_BundlePart::__emplace_back_slow_path_BundlePart((*this).this_, (*this).__args);
    }
}

impl vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_e6c0_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Global_ArrayBuffer::__emplace_back_slow_path_Isolate_ptr_ref_dd69(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
        );
    }
}

impl vector_Global_SharedArrayBuffer_emplace_back_Isolate_ptr_ref_9da1_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Global_SharedArrayBuffer::__emplace_back_slow_path_Isolate_ptr_ref_c2e8(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
        );
    }
}

impl vector_Global_WasmModuleObject_emplace_back_Isolate_ptr_ref_e5fa_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Global_WasmModuleObject::__emplace_back_slow_path_Isolate_ptr_ref_6698(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
        );
    }
}

impl vector_Realm_emplace_back_Isolate_ptr_ref_72fe_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Realm::__emplace_back_slow_path_Isolate_ptr_ref_46ae(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
        );
    }
}

impl vector_Realm_emplace_back_Isolate_ptr_ref_85c8_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Realm::__emplace_back_slow_path_Isolate_ptr_ref_9c9b(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
        );
    }
}

impl vector_3df2 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __position: __wrap_iter_e6a0) -> __wrap_iter_6365 {
        let a_2 = Self::end(this);
        rt::check!(!op_eq_9fab(__position, a_2), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let a_4 = Self::cbegin(this);
        let ps: isize = op_sub_2028(__position, a_4);
        let p: *mut tuple_Global_Promise_67ea =
            __vector_layout_e631::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__destruct_at_end(
            this,
            move__e74a(p.add(1), __vector_layout_e631::__end_ptr(&raw mut (*this).__layout_), p),
        );
        Self::__make_iter(this, p)
    }
}

impl vector_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __position: __wrap_iter_9936) -> __wrap_iter_unique_ptr_SerializationData_ptr {
        let a_2 = Self::end(this);
        rt::check!(!op_eq_unique_ptr_SerializationData_ptr(__position, a_2), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let a_4 = Self::cbegin(this);
        let ps: isize = op_sub_d148(__position, a_4);
        let p: *mut unique_ptr_SerializationData =
            __vector_layout_7820::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__destruct_at_end(
            this,
            move__48b1(p.add(1), __vector_layout_7820::__end_ptr(&raw mut (*this).__layout_), p),
        );
        Self::__make_iter(this, p)
    }
}
