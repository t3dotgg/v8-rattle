//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::__iterator::distance::__Cr_distance_T_T_73_f178b;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Block_484a5, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler};
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__vector::layout::{
    __vector_layout_0ac3, __vector_layout_6c8f, __vector_layout_JsType_allocator_JsType,
    __vector_layout_unique_ptr_Block_90da,
};
use crate::lib::__vector::vector::{
    vector_CodeAssemblerLabel_ptr, vector_JsType, vector_JsType___destroy_vector, vector_pair_const_i8_ptr_i32,
    vector_pair_const_i8_ptr_i32__ConstructTransaction, vector_unique_ptr_Block,
    vector_unique_ptr_Block___destroy_vector, vector_unique_ptr_CodeAssemblerLabel,
    vector_unique_ptr_CodeAssemblerLabel___destroy_vector, vector_unique_ptr_Handler,
    vector_unique_ptr_Handler___destroy_vector,
};

impl rt::Destroy for vector_pair_const_i8_ptr_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_const_i8_ptr_i32) { vector_pair_const_i8_ptr_i32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_CodeAssemblerLabel_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CodeAssemblerLabel_ptr) { vector_CodeAssemblerLabel_ptr::__Cr_dtor_6810b(this) }
}

impl vector_JsType {
    #[inline]
    pub unsafe fn ctor_u8_ptr_0(this: *mut Self, __first: *mut u8, __last: *mut u8) {
        (*this).__layout_ = __vector_layout_JsType_allocator_JsType::new();
        let n = __Cr_distance_T_T_73_f178b::<u8>(__first, __last) as usize;
        Self::__init_with_size_u8_ptr_u8_ptr(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __init_with_size_u8_ptr_u8_ptr(this: *mut Self, __first: *mut u8, __last: *mut u8, __n: usize) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_JsType___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_JsType___destroy_vector>(
            &raw mut guard,
            vector_JsType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__construct_at_end_u8_ptr_u8_ptr(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_JsType___destroy_vector>::__complete(&raw mut guard);
    }
}

impl vector_unique_ptr_CodeAssemblerLabel___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_5ff60(this: *mut Self) {
        if !__vector_layout_6c8f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_CodeAssemblerLabel::__Cr_clear_fb282((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_CodeAssemblerLabel>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_6c8f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_6c8f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_CodeAssemblerLabel::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Block___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_ff29c(this: *mut Self) {
        if !__vector_layout_unique_ptr_Block_90da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Block::__Cr_clear_e09d5((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_Block_484a5>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_unique_ptr_Block_90da::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_unique_ptr_Block_90da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Block::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Handler___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_43db1(this: *mut Self) {
        if !__vector_layout_0ac3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Handler::__Cr_clear_0293e((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Handler>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_0ac3::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_0ac3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Handler::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn __Cr_dtor_ab46c(this: *mut Self) {
        vector_unique_ptr_CodeAssemblerLabel___destroy_vector::__Cr_call_5ff60(
            &mut vector_unique_ptr_CodeAssemblerLabel___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_fb282(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_CodeAssemblerLabel_ptr(
            this,
            __vector_layout_6c8f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_CodeAssemblerLabel_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CodeAssemblerLabel,
    ) {
        let mut soon_to_be_end = __vector_layout_6c8f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_CodeAssemblerLabel>>::destroy_unique_ptr_CodeAssemblerLabel_0(
                *__vector_layout_6c8f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_6c8f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn __Cr_dtor_70ecd(this: *mut Self) {
        vector_unique_ptr_Block___destroy_vector::__Cr_call_ff29c(&mut vector_unique_ptr_Block___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_e09d5(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Block_ptr(
            this,
            __vector_layout_unique_ptr_Block_90da::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Block_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_Block_484a5,
    ) {
        let mut soon_to_be_end = __vector_layout_unique_ptr_Block_90da::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_Block_484a5>>::destroy_unique_ptr_Block_0(
                *__vector_layout_unique_ptr_Block_90da::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_unique_ptr_Block_90da::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn __Cr_dtor_49fbb(this: *mut Self) {
        vector_unique_ptr_Handler___destroy_vector::__Cr_call_43db1(
            &mut vector_unique_ptr_Handler___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_0293e(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Handler_ptr(
            this,
            __vector_layout_0ac3::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Handler_ptr(this: *mut Self, __new_last: *mut unique_ptr_Handler) {
        let mut soon_to_be_end = __vector_layout_0ac3::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Handler>>::destroy_unique_ptr_Handler_0(
                *__vector_layout_0ac3::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_0ac3::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl rt::Destroy for vector_pair_const_i8_ptr_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_const_i8_ptr_i32__ConstructTransaction) {
        vector_pair_const_i8_ptr_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}
