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
use crate::lib::__vector::layout::__vector_layout_string_allocator_string;
use crate::lib::__vector::vector::{vector_string, vector_string___destroy_vector};
use crate::lib::stdexcept::__Cr___throw_length_error_i8_ptr_ab1ed;
use crate::lib::string::string;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_Handle_JSObject_ptr, __wrap_iter_const_ValueType_ptr};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_Handle_Object, allocator_traits_allocator_HeapEntry_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::{__to_address_Handle_Object, __to_address_HeapEntry_ptr};
use crate::src::copies::lib::__split_buffer::{__split_buffer_Handle_Object_ae8b, __split_buffer_size_layout_9159};
use crate::src::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions___destroy_vector_7df6d,
    __Cr___exception_guard_noexceptions___destroy_vector_cc52a,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_0794b,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_100f0,
};
use crate::src::copies::lib::__vector::layout::{
    __Cr___vector_layout_u16_allocator_u16_7021b, __vector_layout_Handle_JSObject_ae24,
    __vector_layout_Handle_Object_091b, __vector_layout_ValueType_allocator_ValueType, __vector_layout_u8_allocator_u8,
    __vector_layout_vector_u16_allocator_vector_u16,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_u16_afb8d, vector_Handle_JSObject, vector_Handle_Object, vector_Handle_Object__ConstructTransaction,
    vector_ValueType, vector_i32, vector_u8, vector_vector_u16, vector_vector_u16__ConstructTransaction,
    vector_vector_u16___destroy_vector,
};
use crate::src::copies::lib::initializer_list::initializer_list_u8;
use crate::src::handles::handles::{Handle_Name, Handle_Object};
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::wasm::value_type::ValueType;
use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::common::copies::lib::__vector::layout::{__vector_layout_1e46, __vector_layout_dcd4};
use crate::test_::common::copies::lib::__vector::vector::{
    vector_DirectHandleUnchecked_JSFunction, vector_unique_ptr_WasmFunctionCompiler,
};
use crate::test_::common::copies::src::handles::handles::DirectHandleUnchecked_JSFunction;
use crate::test_::common::wasm::wasm_run_utils::WasmFunctionCompiler;
use crate::test_::shared::copies::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_vector_i32_ptr;
use crate::test_::shared::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_9581, __wrap_iter_Chunk_ptr, __wrap_iter_Handle_Name_ptr, __wrap_iter_Handle_Object_ptr,
    __wrap_iter_HeapEntry_ptr_ptr, __wrap_iter_vector_i32_ptr,
};
use crate::test_::shared::copies::lib::__memory::allocator_traits::{
    allocator_traits_585c, allocator_traits_allocator_Chunk, allocator_traits_allocator_Handle_Name,
    allocator_traits_allocator_vector_i32, allocator_traits_beb2,
};
use crate::test_::shared::copies::lib::__memory::pointer_traits::{
    __to_address_Chunk, __to_address_DirectHandleUnchecked_JSFunction, __to_address_unique_ptr_WasmFunctionCompiler,
    __to_address_vector_i32,
};
use crate::test_::shared::copies::lib::__memory::uninitialized_algorithms::__uninitialized_allocator_copy_bda2;
use crate::test_::shared::copies::lib::__split_buffer::{
    __split_buffer_4f96, __split_buffer_6ca1, __split_buffer_Chunk_dd2f, __split_buffer_HeapEntry_ptr_b53f,
    __split_buffer_size_layout_2541, __split_buffer_size_layout_7621, __split_buffer_size_layout_7807,
    __split_buffer_size_layout_acf2, __split_buffer_vector_i32_efb5,
};
use crate::test_::shared::copies::lib::__vector::layout::{
    __vector_layout_Chunk_allocator_Chunk, __vector_layout_Handle_Name_fedb, __vector_layout_HeapEntry_ptr_2de6,
    __vector_layout_vector_i32_allocator_vector_i32,
};
use crate::test_::shared::copies::lib::initializer_list::{initializer_list_u16, initializer_list_vector_u16};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_i32 {
    pub __layout_: __vector_layout_vector_i32_allocator_vector_i32,
}

impl rt::Destroy for vector_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_i32) { vector_vector_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Chunk {
    pub __layout_: __vector_layout_Chunk_allocator_Chunk,
}

impl rt::Destroy for vector_Handle_JSObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_JSObject) { vector_Handle_JSObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Handle_Name {
    pub __layout_: __vector_layout_Handle_Name_fedb,
}

impl rt::Destroy for vector_Handle_Name {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_Name) { vector_Handle_Name::dtor(this) }
}

impl rt::Destroy for vector_Handle_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_Object) { vector_Handle_Object::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_HeapEntry_ptr {
    pub __layout_: __vector_layout_HeapEntry_ptr_2de6,
}

impl rt::Destroy for vector_HeapEntry_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_HeapEntry_ptr) { vector_HeapEntry_ptr::dtor(this) }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_dcd4::new() } }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_vector_i32_allocator_vector_i32::new() } }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_Chunk_allocator_Chunk::new() } }
}

impl vector_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_1e46::new() } }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_Handle_Name_fedb::new() } }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_HeapEntry_ptr_2de6::new() } }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_2dce7(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_string_allocator_string::__Cr_new_38f3a();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_7df6d);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_0794b(
            &raw mut guard,
            vector_string___destroy_vector::__Cr_new_vector_string_ref_3002e(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_018dc(this, __n);
            Self::__Cr___construct_at_end_usize_023f0(this, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_7df6d::__complete(&raw mut guard);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_WasmFunctionCompiler___destroy_vector {
    pub __vec_: *mut vector_unique_ptr_WasmFunctionCompiler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_i32___destroy_vector {
    pub __vec_: *mut vector_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Chunk___destroy_vector {
    pub __vec_: *mut vector_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_DirectHandleUnchecked_JSFunction___destroy_vector {
    pub __vec_: *mut vector_DirectHandleUnchecked_JSFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Handle_Name___destroy_vector {
    pub __vec_: *mut vector_Handle_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_HeapEntry_ptr___destroy_vector {
    pub __vec_: *mut vector_HeapEntry_ptr,
}

impl vector_unique_ptr_WasmFunctionCompiler___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_unique_ptr_WasmFunctionCompiler) -> Self { Self { __vec_: __vec } }
}

impl vector_vector_i32___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_vector_i32) -> Self { Self { __vec_: __vec } }
}

impl vector_Chunk___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_Chunk) -> Self { Self { __vec_: __vec } }
}

impl vector_DirectHandleUnchecked_JSFunction___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_DirectHandleUnchecked_JSFunction) -> Self { Self { __vec_: __vec } }
}

impl vector_Handle_Name___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_Handle_Name) -> Self { Self { __vec_: __vec } }
}

impl vector_HeapEntry_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_HeapEntry_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_unique_ptr_WasmFunctionCompiler___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_dcd4::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_WasmFunctionCompiler::clear((*this).__vec_);
            allocator_traits_beb2::deallocate(
                __vector_layout_dcd4::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_dcd4::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_WasmFunctionCompiler::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_i32___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_vector_i32_allocator_vector_i32::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_vector_i32::clear((*this).__vec_);
            allocator_traits_allocator_vector_i32::deallocate(
                __vector_layout_vector_i32_allocator_vector_i32::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_vector_i32_allocator_vector_i32::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_i32::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Chunk___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_Chunk_allocator_Chunk::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Chunk::clear((*this).__vec_);
            allocator_traits_allocator_Chunk::deallocate(
                __vector_layout_Chunk_allocator_Chunk::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Chunk_allocator_Chunk::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Chunk::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_DirectHandleUnchecked_JSFunction___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_1e46::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_DirectHandleUnchecked_JSFunction::clear((*this).__vec_);
            allocator_traits_585c::deallocate(
                __vector_layout_1e46::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_1e46::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_DirectHandleUnchecked_JSFunction::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Handle_Name___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_Handle_Name_fedb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Handle_Name::clear((*this).__vec_);
            allocator_traits_allocator_Handle_Name::deallocate(
                __vector_layout_Handle_Name_fedb::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Handle_Name_fedb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Handle_Name::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_HeapEntry_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_HeapEntry_ptr_2de6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_HeapEntry_ptr::clear((*this).__vec_);
            allocator_traits_allocator_HeapEntry_ptr::deallocate(
                __vector_layout_HeapEntry_ptr_2de6::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_HeapEntry_ptr_2de6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_HeapEntry_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_WasmFunctionCompiler___destroy_vector::call(
            &mut vector_unique_ptr_WasmFunctionCompiler___destroy_vector::new(this),
        );
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_vector_i32___destroy_vector::call(&mut vector_vector_i32___destroy_vector::new(this));
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Chunk___destroy_vector::call(&mut vector_Chunk___destroy_vector::new(this));
    }
}

impl vector_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_DirectHandleUnchecked_JSFunction___destroy_vector::call(
            &mut vector_DirectHandleUnchecked_JSFunction___destroy_vector::new(this),
        );
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Handle_Name___destroy_vector::call(&mut vector_Handle_Name___destroy_vector::new(this));
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_HeapEntry_ptr___destroy_vector::call(&mut vector_HeapEntry_ptr___destroy_vector::new(this));
    }
}

impl vector_vector_u16 {
    #[inline]
    pub unsafe fn ctor_initializer_list_vector_u16(this: *mut Self, __il: initializer_list_vector_u16) {
        (*this).__layout_ = __vector_layout_vector_u16_allocator_vector_u16::new();
        Self::__init_with_size_3d7e(this, __il.begin(), __il.end(), __il.size());
    }
}

impl vector_u8 {
    #[inline]
    pub unsafe fn ctor_initializer_list_u8(this: *mut Self, __il: initializer_list_u8) {
        (*this).__layout_ = __vector_layout_u8_allocator_u8::new();
        Self::__init_with_size_const_u8_ptr_const_u8_ptr(this, __il.begin(), __il.end(), __il.size());
    }
}

impl __Cr_vector_u16_afb8d {
    #[inline]
    pub unsafe fn ctor_initializer_list_u16(this: *mut Self, __il: initializer_list_u16) {
        (*this).__layout_ = __Cr___vector_layout_u16_allocator_u16_7021b::new();
        Self::__init_with_size_const_u16_ptr_const_u16_ptr(this, __il.begin(), __il.end(), __il.size());
    }
}

impl vector_vector_i32 {
    //
    // Iterators
    //
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_vector_i32_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_vector_i32_ptr_0(
                __vector_layout_vector_i32_allocator_vector_i32::__begin_ptr(&raw mut (*this).__layout_),
            ),
        )
    }
}

impl vector_Handle_JSObject {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_Handle_JSObject_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Handle_JSObject_ptr_0(__vector_layout_Handle_JSObject_ae24::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_ValueType {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_ValueType_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_ValueType_ptr_0(
                __vector_layout_ValueType_allocator_ValueType::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_9581 {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_b530(__vector_layout_dcd4::__end_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_vector_i32_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_vector_i32_ptr_0(
                __vector_layout_vector_i32_allocator_vector_i32::__end_ptr(&raw mut (*this).__layout_),
            ),
        )
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Chunk_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Chunk_ptr_0(__vector_layout_Chunk_allocator_Chunk::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Handle_Name_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Handle_Name_ptr_0(__vector_layout_Handle_Name_fedb::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Handle_Object {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Handle_Object_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Handle_Object_ptr_0(__vector_layout_Handle_Object_091b::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_HeapEntry_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_HeapEntry_ptr_ptr_0(__vector_layout_HeapEntry_ptr_2de6::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_ValueType {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_ValueType_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_ValueType_ptr_0(
                __vector_layout_ValueType_allocator_ValueType::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator___wrap_iter_vector_i32_ptr {
        reverse_iterator___wrap_iter_vector_i32_ptr::new(Self::end(this))
    }

    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator___wrap_iter_vector_i32_ptr {
        reverse_iterator___wrap_iter_vector_i32_ptr::new(Self::begin(this))
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    //
    // [vector.capacity], capacity
    //
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_dcd4::__size(&raw const (*this).__layout_) }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_vector_i32_allocator_vector_i32::__size(&raw const (*this).__layout_)
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_Chunk_allocator_Chunk::__size(&raw const (*this).__layout_)
    }
}

impl vector_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_1e46::__size(&raw const (*this).__layout_) }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_Handle_Name_fedb::__size(&raw const (*this).__layout_)
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_HeapEntry_ptr_2de6::__size(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_dcd4::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_vector_i32_allocator_vector_i32::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_Chunk_allocator_Chunk::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_1e46::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_Handle_Name_fedb::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_HeapEntry_ptr_2de6::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_dcd4::__empty(&raw const (*this).__layout_) }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_vector_i32_allocator_vector_i32::__empty(&raw const (*this).__layout_)
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_Chunk_allocator_Chunk::__empty(&raw const (*this).__layout_)
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_Handle_Name_fedb::__empty(&raw const (*this).__layout_)
    }
}

impl vector_Handle_Object {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_Handle_Object_091b::__empty(&raw const (*this).__layout_)
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_HeapEntry_ptr_2de6::__empty(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_beb2::max_size_dd22(*__vector_layout_dcd4::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_vector_i32::max_size_allocator_vector_i32_0(
            *__vector_layout_vector_i32_allocator_vector_i32::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_Chunk::max_size_allocator_Chunk_0(
            *__vector_layout_Chunk_allocator_Chunk::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_585c::max_size_5939(*__vector_layout_1e46::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_Handle_Name::max_size_allocator_Handle_Name_0(
            *__vector_layout_Handle_Name_fedb::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_HeapEntry_ptr::max_size_allocator_HeapEntry_ptr_0(
            *__vector_layout_HeapEntry_ptr_2de6::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    //
    // element access
    //
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut unique_ptr_WasmFunctionCompiler {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_dcd4::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut vector_i32 {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_vector_i32_allocator_vector_i32::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_JSFunction {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_1e46::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Handle_Name {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_Handle_Name_fedb::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_vector_u16 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const __Cr_vector_u16_afb8d {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_vector_u16_allocator_vector_u16::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut unique_ptr_WasmFunctionCompiler {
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

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut vector_i32 {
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

impl vector_Chunk {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Collector_i8_Chunk {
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

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Handle_Name {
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

impl vector_Handle_Object {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Handle_Object {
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

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut HeapEntry {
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

impl vector_string {
    //
    // [vector.data], data access
    //
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut string {
        __vector_layout_string_allocator_string::__data(&raw mut (*this).__layout_)
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const *mut HeapEntry) {
        Self::emplace_back_HeapEntry_ptr_ref(this, __x);
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut vector_i32) { Self::emplace_back_vector_i32(this, __x); }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut Collector_i8_Chunk) { Self::emplace_back_Chunk(this, __x); }
}

impl vector_Handle_Object {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut Handle_Object) { Self::emplace_back_Handle_Object(this, __x); }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_WasmFunctionCompiler_ptr(
        this: *mut Self,
        __args: *mut *mut WasmFunctionCompiler,
    ) {
        let mut tx = vector_unique_ptr_WasmFunctionCompiler__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_beb2::construct_dc34(
            *__vector_layout_dcd4::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_WasmFunctionCompiler(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_vector_i32(this: *mut Self, __args: *mut vector_i32) {
        let mut tx = vector_vector_i32__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_vector_i32::construct_vector_i32_vector_i32_0(
            *__vector_layout_vector_i32_allocator_vector_i32::__alloc(&raw mut (*this).__layout_),
            __to_address_vector_i32(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Chunk(this: *mut Self, __args: *mut Collector_i8_Chunk) {
        let mut tx = vector_Chunk__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Chunk::construct_Chunk_Chunk_0(
            *__vector_layout_Chunk_allocator_Chunk::__alloc(&raw mut (*this).__layout_),
            __to_address_Chunk(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Handle_Object {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Handle_Object(this: *mut Self, __args: *mut Handle_Object) {
        let mut tx = vector_Handle_Object__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Handle_Object::construct_Handle_Object_Handle_Object_0(
            *__vector_layout_Handle_Object_091b::__alloc(&raw mut (*this).__layout_),
            __to_address_Handle_Object(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_HeapEntry_ptr_ref(this: *mut Self, __args: *const *mut HeapEntry) {
        let mut tx = vector_HeapEntry_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_HeapEntry_ptr::construct_HeapEntry_ptr_b057(
            *__vector_layout_HeapEntry_ptr_2de6::__alloc(&raw mut (*this).__layout_),
            __to_address_HeapEntry_ptr(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_dcd4::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_vector_i32_allocator_vector_i32::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_Chunk_allocator_Chunk::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_1e46::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_Handle_Name_fedb::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_HeapEntry_ptr_2de6::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_vector_u16 {
    #[inline]
    pub unsafe fn __init_with_size_3d7e(
        this: *mut Self,
        __first: *const __Cr_vector_u16_afb8d,
        __last: *const __Cr_vector_u16_afb8d,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_cc52a);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_100f0(
            &raw mut guard,
            vector_vector_u16___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_9d74(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_cc52a::__complete(&raw mut guard);
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut unique_ptr_WasmFunctionCompiler) -> __wrap_iter_9581 {
        __wrap_iter_9581::new(__p)
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut vector_i32) -> __wrap_iter_vector_i32_ptr {
        __wrap_iter_vector_i32_ptr::new(__p)
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut Collector_i8_Chunk) -> __wrap_iter_Chunk_ptr {
        __wrap_iter_Chunk_ptr::new(__p)
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut Handle_Name) -> __wrap_iter_Handle_Name_ptr {
        __wrap_iter_Handle_Name_ptr::new(__p)
    }
}

impl vector_Handle_Object {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut Handle_Object) -> __wrap_iter_Handle_Object_ptr {
        __wrap_iter_Handle_Object_ptr::new(__p)
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut *mut HeapEntry) -> __wrap_iter_HeapEntry_ptr_ptr {
        __wrap_iter_HeapEntry_ptr_ptr::new(__p)
    }
}

impl vector_ValueType {
    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __p: *const ValueType) -> __wrap_iter_const_ValueType_ptr {
        __wrap_iter_const_ValueType_ptr::new(__p)
    }
}

impl vector_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut DirectHandleUnchecked_JSFunction) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_WasmFunctionCompiler__ConstructTransaction {
    pub __v_: *mut vector_unique_ptr_WasmFunctionCompiler,
    pub __pos_: *mut unique_ptr_WasmFunctionCompiler,
    pub __new_end_: *const unique_ptr_WasmFunctionCompiler,
}

impl rt::Destroy for vector_unique_ptr_WasmFunctionCompiler__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_WasmFunctionCompiler__ConstructTransaction) {
        vector_unique_ptr_WasmFunctionCompiler__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_i32__ConstructTransaction {
    pub __v_: *mut vector_vector_i32,
    pub __pos_: *mut vector_i32,
    pub __new_end_: *const vector_i32,
}

impl rt::Destroy for vector_vector_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_i32__ConstructTransaction) {
        vector_vector_i32__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Chunk__ConstructTransaction {
    pub __v_: *mut vector_Chunk,
    pub __pos_: *mut Collector_i8_Chunk,
    pub __new_end_: *const Collector_i8_Chunk,
}

impl rt::Destroy for vector_Chunk__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Chunk__ConstructTransaction) { vector_Chunk__ConstructTransaction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_DirectHandleUnchecked_JSFunction__ConstructTransaction {
    pub __v_: *mut vector_DirectHandleUnchecked_JSFunction,
    pub __pos_: *mut DirectHandleUnchecked_JSFunction,
    pub __new_end_: *const DirectHandleUnchecked_JSFunction,
}

impl rt::Destroy for vector_DirectHandleUnchecked_JSFunction__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DirectHandleUnchecked_JSFunction__ConstructTransaction) {
        vector_DirectHandleUnchecked_JSFunction__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Handle_Name__ConstructTransaction {
    pub __v_: *mut vector_Handle_Name,
    pub __pos_: *mut Handle_Name,
    pub __new_end_: *const Handle_Name,
}

impl rt::Destroy for vector_Handle_Name__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_Name__ConstructTransaction) {
        vector_Handle_Name__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_HeapEntry_ptr__ConstructTransaction {
    pub __v_: *mut vector_HeapEntry_ptr,
    pub __pos_: *mut *mut HeapEntry,
    pub __new_end_: *const *mut HeapEntry,
}

impl rt::Destroy for vector_HeapEntry_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_HeapEntry_ptr__ConstructTransaction) {
        vector_HeapEntry_ptr__ConstructTransaction::dtor(this)
    }
}

impl vector_unique_ptr_WasmFunctionCompiler__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_unique_ptr_WasmFunctionCompiler, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_dcd4::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<unique_ptr_WasmFunctionCompiler>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_vector_i32__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_vector_i32, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_vector_i32_allocator_vector_i32::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<vector_i32>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_Chunk__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_Chunk, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_Chunk_allocator_Chunk::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<Collector_i8_Chunk>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_DirectHandleUnchecked_JSFunction__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_DirectHandleUnchecked_JSFunction, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_1e46::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<DirectHandleUnchecked_JSFunction>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_Handle_Name__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_Handle_Name, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_Handle_Name_fedb::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<Handle_Name>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_HeapEntry_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_HeapEntry_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_HeapEntry_ptr_2de6::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<*mut HeapEntry>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_unique_ptr_WasmFunctionCompiler__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_dcd4::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const unique_ptr_WasmFunctionCompiler != (*this).__new_end_ {}
    }
}

impl vector_vector_i32__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_vector_i32_allocator_vector_i32::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const vector_i32 != (*this).__new_end_ {}
    }
}

impl vector_Chunk__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_Chunk_allocator_Chunk::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const Collector_i8_Chunk != (*this).__new_end_ {}
    }
}

impl vector_DirectHandleUnchecked_JSFunction__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_1e46::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const DirectHandleUnchecked_JSFunction != (*this).__new_end_ {}
    }
}

impl vector_Handle_Name__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_Handle_Name_fedb::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const Handle_Name != (*this).__new_end_ {}
    }
}

impl vector_HeapEntry_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_HeapEntry_ptr_2de6::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const *mut HeapEntry != (*this).__new_end_ {}
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_WasmFunctionCompiler) {
        let mut soon_to_be_end = __vector_layout_dcd4::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_beb2::destroy_1f8d(
                *__vector_layout_dcd4::__alloc(&raw mut (*this).__layout_),
                __to_address_unique_ptr_WasmFunctionCompiler(soon_to_be_end),
            );
        }
        __vector_layout_dcd4::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut vector_i32) {
        let mut soon_to_be_end = __vector_layout_vector_i32_allocator_vector_i32::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_vector_i32::destroy_vector_i32_0(
                *__vector_layout_vector_i32_allocator_vector_i32::__alloc(&raw mut (*this).__layout_),
                __to_address_vector_i32(soon_to_be_end),
            );
        }
        __vector_layout_vector_i32_allocator_vector_i32::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut Collector_i8_Chunk) {
        let mut soon_to_be_end = __vector_layout_Chunk_allocator_Chunk::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_Chunk::destroy_Chunk_0(
                *__vector_layout_Chunk_allocator_Chunk::__alloc(&raw mut (*this).__layout_),
                __to_address_Chunk(soon_to_be_end),
            );
        }
        __vector_layout_Chunk_allocator_Chunk::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut DirectHandleUnchecked_JSFunction) {
        let mut soon_to_be_end = __vector_layout_1e46::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_1e46::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut Handle_Name) {
        let mut soon_to_be_end = __vector_layout_Handle_Name_fedb::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_Handle_Name_fedb::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *mut HeapEntry) {
        let mut soon_to_be_end = __vector_layout_HeapEntry_ptr_2de6::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_HeapEntry_ptr_2de6::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn __add_alignment_assumption_b530(
        __p: *mut unique_ptr_WasmFunctionCompiler,
    ) -> *mut unique_ptr_WasmFunctionCompiler {
        __p
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn __add_alignment_assumption_vector_i32_ptr_0(__p: *mut vector_i32) -> *mut vector_i32 { __p }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn __add_alignment_assumption_Chunk_ptr_0(__p: *mut Collector_i8_Chunk) -> *mut Collector_i8_Chunk {
        __p
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn __add_alignment_assumption_Handle_Name_ptr_0(__p: *mut Handle_Name) -> *mut Handle_Name { __p }
}

impl vector_Handle_Object {
    #[inline]
    pub unsafe fn __add_alignment_assumption_Handle_Object_ptr_0(__p: *mut Handle_Object) -> *mut Handle_Object { __p }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_HeapEntry_ptr_ptr_0(__p: *mut *mut HeapEntry) -> *mut *mut HeapEntry {
        __p
    }
}

impl vector_ValueType {
    #[inline]
    pub unsafe fn __add_alignment_assumption_const_ValueType_ptr_0(__p: *const ValueType) -> *const ValueType { __p }
}

impl vector_unique_ptr_WasmFunctionCompiler {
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

impl vector_vector_i32 {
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

impl vector_Chunk {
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

impl vector_DirectHandleUnchecked_JSFunction {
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

impl vector_Handle_Name {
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

impl vector_HeapEntry_ptr {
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

impl vector_DirectHandleUnchecked_JSFunction {
    //  Default constructs __n objects starting at __layout_.__end_ptr()
    //  throws if construction throws
    //  Precondition:  __n > 0
    //  Precondition:  size() + __n <= capacity()
    //  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize) {
        let mut tx = vector_DirectHandleUnchecked_JSFunction__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const DirectHandleUnchecked_JSFunction != new_end {
            allocator_traits_585c::construct_bf31(
                *__vector_layout_1e46::__alloc(&raw mut (*this).__layout_),
                __to_address_DirectHandleUnchecked_JSFunction(pos),
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_vector_u16 {
    #[inline]
    pub unsafe fn __construct_at_end_9d74(
        this: *mut Self,
        __first: *const __Cr_vector_u16_afb8d,
        __last: *const __Cr_vector_u16_afb8d,
        __n: usize,
    ) {
        let mut tx = vector_vector_u16__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_bda2(
            __vector_layout_vector_u16_allocator_vector_u16::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_WasmFunctionCompiler_ptr(
        this: *mut Self,
        __args: *mut *mut WasmFunctionCompiler,
    ) -> *mut unique_ptr_WasmFunctionCompiler {
        let mut v = rt::room!(__split_buffer_6ca1);
        __split_buffer_6ca1::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_dcd4::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_acf2::end(&raw mut v.base);
        allocator_traits_beb2::construct_dc34(
            *__vector_layout_dcd4::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_WasmFunctionCompiler(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_acf2::__set_sentinel(&raw mut v.base, end);
        __vector_layout_dcd4::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_vector_i32(this: *mut Self, __args: *mut vector_i32) -> *mut vector_i32 {
        let mut v = rt::room!(__split_buffer_vector_i32_efb5);
        __split_buffer_vector_i32_efb5::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_vector_i32_allocator_vector_i32::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_2541::end(&raw mut v.base);
        allocator_traits_allocator_vector_i32::construct_vector_i32_vector_i32_0(
            *__vector_layout_vector_i32_allocator_vector_i32::__alloc(&raw mut (*this).__layout_),
            __to_address_vector_i32(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_2541::__set_sentinel(&raw mut v.base, end);
        __vector_layout_vector_i32_allocator_vector_i32::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Chunk(
        this: *mut Self,
        __args: *mut Collector_i8_Chunk,
    ) -> *mut Collector_i8_Chunk {
        let mut v = rt::room!(__split_buffer_Chunk_dd2f);
        __split_buffer_Chunk_dd2f::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Chunk_allocator_Chunk::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7621::end(&raw mut v.base);
        allocator_traits_allocator_Chunk::construct_Chunk_Chunk_0(
            *__vector_layout_Chunk_allocator_Chunk::__alloc(&raw mut (*this).__layout_),
            __to_address_Chunk(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7621::__set_sentinel(&raw mut v.base, end);
        __vector_layout_Chunk_allocator_Chunk::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_Handle_Object {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Handle_Object(
        this: *mut Self,
        __args: *mut Handle_Object,
    ) -> *mut Handle_Object {
        let mut v = rt::room!(__split_buffer_Handle_Object_ae8b);
        __split_buffer_Handle_Object_ae8b::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Handle_Object_091b::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_9159::end(&raw mut v.base);
        allocator_traits_allocator_Handle_Object::construct_Handle_Object_Handle_Object_0(
            *__vector_layout_Handle_Object_091b::__alloc(&raw mut (*this).__layout_),
            __to_address_Handle_Object(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_9159::__set_sentinel(&raw mut v.base, end);
        __vector_layout_Handle_Object_091b::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_HeapEntry_ptr_ref(
        this: *mut Self,
        __args: *const *mut HeapEntry,
    ) -> *mut *mut HeapEntry {
        let mut v = rt::room!(__split_buffer_HeapEntry_ptr_b53f);
        __split_buffer_HeapEntry_ptr_b53f::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_HeapEntry_ptr_2de6::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7807::end(&raw mut v.base);
        allocator_traits_allocator_HeapEntry_ptr::construct_HeapEntry_ptr_b057(
            *__vector_layout_HeapEntry_ptr_2de6::__alloc(&raw mut (*this).__layout_),
            __to_address_HeapEntry_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7807::__set_sentinel(&raw mut v.base, end);
        __vector_layout_HeapEntry_ptr_2de6::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

// This makes the compiler inline `__else()` if `__cond` is known to be false. Currently LLVM doesn't do that without
// the `__builtin_constant_p`, since it considers `__else` unlikely even through it's known to be run.
// See https://llvm.org/PR154292
#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_204da(
    __cond: bool,
    __if: vector_Handle_Object_emplace_back_Handle_Object_Lambda_1088,
    __else: vector_Handle_Object_emplace_back_Handle_Object_Lambda_1092,
) {
    if __cond {
        vector_Handle_Object_emplace_back_Handle_Object_Lambda_1088::call(&raw const __if);
    } else {
        vector_Handle_Object_emplace_back_Handle_Object_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_94633(
    __cond: bool,
    __if: vector_Chunk_emplace_back_Chunk_Lambda_1088,
    __else: vector_Chunk_emplace_back_Chunk_Lambda_1092,
) {
    if __cond {
        vector_Chunk_emplace_back_Chunk_Lambda_1088::call(&raw const __if);
    } else {
        vector_Chunk_emplace_back_Chunk_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f1793(
    __cond: bool,
    __if: vector_HeapEntry_ptr_emplace_back_HeapEntry_ptr_ref_Lambda_1088,
    __else: vector_HeapEntry_ptr_emplace_back_HeapEntry_ptr_ref_Lambda_1092,
) {
    if __cond {
        vector_HeapEntry_ptr_emplace_back_HeapEntry_ptr_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_HeapEntry_ptr_emplace_back_HeapEntry_ptr_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_4872d(
    __cond: bool,
    __if: vector_vector_i32_emplace_back_vector_i32_Lambda_1088,
    __else: vector_vector_i32_emplace_back_vector_i32_Lambda_1092,
) {
    if __cond {
        vector_vector_i32_emplace_back_vector_i32_Lambda_1088::call(&raw const __if);
    } else {
        vector_vector_i32_emplace_back_vector_i32_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2c39d(
    __cond: bool,
    __if: vector_unique_ptr_WasmFunctionCompiler_emplace_back_WasmFunctionCompiler_ptr_Lambda_1088,
    __else: vector_unique_ptr_WasmFunctionCompiler_emplace_back_WasmFunctionCompiler_ptr_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_WasmFunctionCompiler_emplace_back_WasmFunctionCompiler_ptr_Lambda_1088::call(&raw const __if);
    } else {
        vector_unique_ptr_WasmFunctionCompiler_emplace_back_WasmFunctionCompiler_ptr_Lambda_1092::call(
            &raw const __else,
        );
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn emplace_back_WasmFunctionCompiler_ptr(
        this: *mut Self,
        __args: *mut *mut WasmFunctionCompiler,
    ) -> *mut unique_ptr_WasmFunctionCompiler {
        let mut end = __vector_layout_dcd4::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2c39d(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_WasmFunctionCompiler_emplace_back_WasmFunctionCompiler_ptr_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_WasmFunctionCompiler_emplace_back_WasmFunctionCompiler_ptr_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_dcd4::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_vector_i32 {
    #[inline]
    pub unsafe fn emplace_back_vector_i32(this: *mut Self, __args: *mut vector_i32) -> *mut vector_i32 {
        let mut end = __vector_layout_vector_i32_allocator_vector_i32::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_4872d(
            Self::size(this) != Self::capacity(this),
            vector_vector_i32_emplace_back_vector_i32_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_vector_i32_emplace_back_vector_i32_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_vector_i32_allocator_vector_i32::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn emplace_back_Chunk(this: *mut Self, __args: *mut Collector_i8_Chunk) -> *mut Collector_i8_Chunk {
        let mut end = __vector_layout_Chunk_allocator_Chunk::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_94633(
            Self::size(this) != Self::capacity(this),
            vector_Chunk_emplace_back_Chunk_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_Chunk_emplace_back_Chunk_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_Chunk_allocator_Chunk::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Handle_Object {
    #[inline]
    pub unsafe fn emplace_back_Handle_Object(this: *mut Self, __args: *mut Handle_Object) -> *mut Handle_Object {
        let mut end = __vector_layout_Handle_Object_091b::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_204da(
            Self::size(this) != Self::capacity(this),
            vector_Handle_Object_emplace_back_Handle_Object_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_Handle_Object_emplace_back_Handle_Object_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_Handle_Object_091b::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn emplace_back_HeapEntry_ptr_ref(
        this: *mut Self,
        __args: *const *mut HeapEntry,
    ) -> *mut *mut HeapEntry {
        let mut end = __vector_layout_HeapEntry_ptr_2de6::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f1793(
            Self::size(this) != Self::capacity(this),
            vector_HeapEntry_ptr_emplace_back_HeapEntry_ptr_ref_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_HeapEntry_ptr_emplace_back_HeapEntry_ptr_ref_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_HeapEntry_ptr_2de6::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_HeapEntry_ptr_emplace_back_HeapEntry_ptr_ref_Lambda_1088 {
    pub __args: *const *mut HeapEntry,
    pub this_: *mut vector_HeapEntry_ptr,
    pub __end: *mut *mut *mut HeapEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_i32_emplace_back_vector_i32_Lambda_1088 {
    pub __args: *mut vector_i32,
    pub this_: *mut vector_vector_i32,
    pub __end: *mut *mut vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Handle_Object_emplace_back_Handle_Object_Lambda_1088 {
    pub __args: *mut Handle_Object,
    pub this_: *mut vector_Handle_Object,
    pub __end: *mut *mut Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Chunk_emplace_back_Chunk_Lambda_1088 {
    pub __args: *mut Collector_i8_Chunk,
    pub this_: *mut vector_Chunk,
    pub __end: *mut *mut Collector_i8_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_WasmFunctionCompiler_emplace_back_WasmFunctionCompiler_ptr_Lambda_1088 {
    pub __args: *mut *mut WasmFunctionCompiler,
    pub this_: *mut vector_unique_ptr_WasmFunctionCompiler,
    pub __end: *mut *mut unique_ptr_WasmFunctionCompiler,
}

impl vector_unique_ptr_WasmFunctionCompiler_emplace_back_WasmFunctionCompiler_ptr_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_WasmFunctionCompiler::__emplace_back_assume_capacity_WasmFunctionCompiler_ptr(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_vector_i32_emplace_back_vector_i32_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_vector_i32::__emplace_back_assume_capacity_vector_i32((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Chunk_emplace_back_Chunk_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Chunk::__emplace_back_assume_capacity_Chunk((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Handle_Object_emplace_back_Handle_Object_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Handle_Object::__emplace_back_assume_capacity_Handle_Object((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_HeapEntry_ptr_emplace_back_HeapEntry_ptr_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_HeapEntry_ptr::__emplace_back_assume_capacity_HeapEntry_ptr_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_i32_emplace_back_vector_i32_Lambda_1092 {
    pub __end: *mut *mut vector_i32,
    pub __args: *mut vector_i32,
    pub this_: *mut vector_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Handle_Object_emplace_back_Handle_Object_Lambda_1092 {
    pub __end: *mut *mut Handle_Object,
    pub __args: *mut Handle_Object,
    pub this_: *mut vector_Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Chunk_emplace_back_Chunk_Lambda_1092 {
    pub __end: *mut *mut Collector_i8_Chunk,
    pub __args: *mut Collector_i8_Chunk,
    pub this_: *mut vector_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_WasmFunctionCompiler_emplace_back_WasmFunctionCompiler_ptr_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_WasmFunctionCompiler,
    pub __args: *mut *mut WasmFunctionCompiler,
    pub this_: *mut vector_unique_ptr_WasmFunctionCompiler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_HeapEntry_ptr_emplace_back_HeapEntry_ptr_ref_Lambda_1092 {
    pub __end: *mut *mut *mut HeapEntry,
    pub __args: *const *mut HeapEntry,
    pub this_: *mut vector_HeapEntry_ptr,
}

impl vector_unique_ptr_WasmFunctionCompiler_emplace_back_WasmFunctionCompiler_ptr_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_WasmFunctionCompiler::__emplace_back_slow_path_WasmFunctionCompiler_ptr(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_vector_i32_emplace_back_vector_i32_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_vector_i32::__emplace_back_slow_path_vector_i32((*this).this_, (*this).__args);
    }
}

impl vector_Chunk_emplace_back_Chunk_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Chunk::__emplace_back_slow_path_Chunk((*this).this_, (*this).__args);
    }
}

impl vector_Handle_Object_emplace_back_Handle_Object_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Handle_Object::__emplace_back_slow_path_Handle_Object((*this).this_, (*this).__args);
    }
}

impl vector_HeapEntry_ptr_emplace_back_HeapEntry_ptr_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_HeapEntry_ptr::__emplace_back_slow_path_HeapEntry_ptr_ref((*this).this_, (*this).__args);
    }
}

impl vector_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn resize(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                let mut v = rt::room!(__split_buffer_4f96);
                __split_buffer_4f96::ctor(
                    &raw mut v,
                    Self::__recommend(this, __new_size),
                    current_size,
                    *__vector_layout_1e46::__alloc(&raw mut (*this).__layout_),
                );
                let ___v = rt::guard(&raw mut v);
                __split_buffer_4f96::__construct_at_end(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout_1e46::__relocate(&raw mut (*this).__layout_, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_1e46::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}
