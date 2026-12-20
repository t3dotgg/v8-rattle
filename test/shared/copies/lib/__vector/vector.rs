//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__vector::layout::{
    __vector_layout_dcd4, __vector_layout_string_allocator_string, __vector_layout_vector_u16_allocator_vector_u16,
};
use crate::lib::__vector::vector::{
    vector_DirectHandleUnchecked_JSFunction__ConstructTransaction, vector_Handle_JSObject, vector_Handle_Name,
    vector_Handle_Object, vector_HeapEntry_ptr, vector_pair_const_UseCounterFeature_i32__ConstructTransaction,
    vector_string, vector_string___destroy_vector, vector_u16, vector_unique_ptr_WasmFunctionCompiler,
    vector_unique_ptr_WasmFunctionCompiler___destroy_vector, vector_vector_i32, vector_vector_u16,
};
use crate::lib::initializer_list::initializer_list;

impl rt::Destroy for vector_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_i32) { vector_vector_i32::__Cr_dtor_ac359(this) }
}

impl rt::Destroy for vector_Handle_JSObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_JSObject) { vector_Handle_JSObject::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_Name {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_Name) { vector_Handle_Name::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_Object) { vector_Handle_Object::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_HeapEntry_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_HeapEntry_ptr) { vector_HeapEntry_ptr::__Cr_dtor_6810b(this) }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_2dce7(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_string_allocator_string::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_string___destroy_vector>(
            &raw mut guard,
            vector_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_023f0(this, __n);
        }
        __exception_guard_noexceptions::<vector_string___destroy_vector>::__complete(&raw mut guard);
    }
}

impl vector_unique_ptr_WasmFunctionCompiler___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_ba388(this: *mut Self) {
        if !__vector_layout_dcd4::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_WasmFunctionCompiler::__Cr_clear_e0d1e((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_WasmFunctionCompiler>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_dcd4::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_dcd4::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_WasmFunctionCompiler::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn __Cr_dtor_9b6b7(this: *mut Self) {
        vector_unique_ptr_WasmFunctionCompiler___destroy_vector::__Cr_call_ba388(
            &mut vector_unique_ptr_WasmFunctionCompiler___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_e0d1e(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_WasmFunctionCompiler_ptr(
            this,
            __vector_layout_dcd4::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_WasmFunctionCompiler_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_WasmFunctionCompiler,
    ) {
        let mut soon_to_be_end = __vector_layout_dcd4::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_WasmFunctionCompiler>>::destroy_1f8d(
                *__vector_layout_dcd4::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_dcd4::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_vector_u16 {
    #[inline]
    pub unsafe fn ctor_initializer_list_vector_u16(this: *mut Self, __il: initializer_list<vector_u16>) {
        (*this).__layout_ = __vector_layout_vector_u16_allocator_vector_u16::new();
        Self::__Cr___init_with_size_T_T_usize_630_e3a47(this, __il.begin(), __il.end(), __il.size());
    }
}

impl rt::Destroy for vector_pair_const_UseCounterFeature_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_const_UseCounterFeature_i32__ConstructTransaction) {
        vector_pair_const_UseCounterFeature_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_DirectHandleUnchecked_JSFunction__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DirectHandleUnchecked_JSFunction__ConstructTransaction) {
        vector_DirectHandleUnchecked_JSFunction__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}
