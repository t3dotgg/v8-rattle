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
use crate::lib::__split_buffer::{__Cr___split_buffer_03b59, __split_buffer_size_layout_5d90};
use crate::lib::__vector::layout::__vector_layout_fd13;
use crate::lib::__vector::vector::{vector_variant_i32_string, vector_variant_i32_string___destroy_vector};
use crate::lib::variant::variant_i32_string;

impl rt::Destroy for vector_variant_i32_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_variant_i32_string) { vector_variant_i32_string::__Cr_dtor_de9bd(this) }
}

impl vector_variant_i32_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_08178(this: *mut Self) {
        if !__vector_layout_fd13::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_variant_i32_string::__Cr_clear_2b8bb((*this).__vec_);
            allocator_traits::<allocator<variant_i32_string>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_fd13::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_fd13::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_variant_i32_string::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn __Cr_dtor_de9bd(this: *mut Self) {
        vector_variant_i32_string___destroy_vector::__Cr_call_08178(
            &mut vector_variant_i32_string___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_2b8bb(this: *mut Self) {
        Self::__base_destruct_at_end_variant_i32_string_ptr(
            this,
            __vector_layout_fd13::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_variant_i32_string_ptr(this: *mut Self, __new_last: *mut variant_i32_string) {
        let mut soon_to_be_end = __vector_layout_fd13::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<variant_i32_string>>::destroy_variant_i32_string_0(
                *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_fd13::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_const_i8_ptr(
        this: *mut Self,
        __args: *mut *const i8,
    ) -> *mut variant_i32_string {
        rt::local!(v, __Cr___split_buffer_03b59<variant_i32_string>);
        __Cr___split_buffer_03b59::<variant_i32_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5d90::end(v as *mut __split_buffer_size_layout_5d90);
        allocator_traits::<allocator<variant_i32_string>>::construct_8124(
            *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5d90::__set_sentinel(v as *mut __split_buffer_size_layout_5d90, end);
        __vector_layout_fd13::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<variant_i32_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_i32_ref_i32_ref_1057_ec7f7(
        this: *mut Self,
        __args: *mut i32,
    ) -> *mut variant_i32_string {
        rt::local!(v, __Cr___split_buffer_03b59<variant_i32_string>);
        __Cr___split_buffer_03b59::<variant_i32_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5d90::end(v as *mut __split_buffer_size_layout_5d90);
        allocator_traits::<allocator<variant_i32_string>>::construct_variant_i32_string_i32_ref_0(
            *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5d90::__set_sentinel(v as *mut __split_buffer_size_layout_5d90, end);
        __vector_layout_fd13::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<variant_i32_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_const_i8_ptr(this: *mut Self, __args: *mut *const i8) -> *mut variant_i32_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<variant_i32_string>>::construct_8124(
                *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
                __vector_layout_fd13::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_fd13::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_const_i8_ptr(this, __args);
        }
        __vector_layout_fd13::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_i32_ref_i32_ref_1088_d6ec2(
        this: *mut Self,
        __args: *mut i32,
    ) -> *mut variant_i32_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<variant_i32_string>>::construct_variant_i32_string_i32_ref_0(
                *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
                __vector_layout_fd13::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_fd13::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_i32_ref_i32_ref_1057_ec7f7(this, __args);
        }
        __vector_layout_fd13::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}
