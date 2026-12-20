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
use crate::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::lib::__split_buffer::{__Cr___split_buffer_03b59, __split_buffer_size_layout_95c8};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__vector::layout::{__vector_layout_20c7, __vector_layout_TypedObject_9409, __vector_layout_f68f};
use crate::lib::__vector::vector::{
    vector_TypedObject, vector_TypedObject___destroy_vector, vector_unique_ptr_ObjectProperty,
    vector_unique_ptr_ObjectProperty___destroy_vector, vector_unique_ptr_StructProperty,
    vector_unique_ptr_StructProperty___destroy_vector,
};
use crate::tools::debug_helper::get_object_properties::TypedObject;

impl rt::Destroy for vector_unique_ptr_ObjectProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_ObjectProperty) {
        vector_unique_ptr_ObjectProperty::__Cr_dtor_fd458(this)
    }
}

impl rt::Destroy for vector_unique_ptr_StructProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_StructProperty) {
        vector_unique_ptr_StructProperty::__Cr_dtor_d36f2(this)
    }
}

impl vector_unique_ptr_ObjectProperty___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_9ff73(this: *mut Self) {
        if !__vector_layout_f68f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_ObjectProperty::__Cr_clear_c5dde((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_ObjectProperty>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_f68f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f68f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_ObjectProperty::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_StructProperty___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_54cb1(this: *mut Self) {
        if !__vector_layout_20c7::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_StructProperty::__Cr_clear_d8a11((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_StructProperty>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_20c7::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_20c7::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_StructProperty::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TypedObject___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_faf03(this: *mut Self) {
        if !__vector_layout_TypedObject_9409::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TypedObject::__Cr_clear_d5e66((*this).__vec_);
            allocator_traits::<allocator<TypedObject>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_TypedObject_9409::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TypedObject_9409::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TypedObject::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn __Cr_dtor_fd458(this: *mut Self) {
        vector_unique_ptr_ObjectProperty___destroy_vector::__Cr_call_9ff73(
            &mut vector_unique_ptr_ObjectProperty___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn op_assign_vector_unique_ptr_ObjectProperty_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_unique_ptr_ObjectProperty_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __Cr_clear_c5dde(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_ObjectProperty_ptr(
            this,
            __vector_layout_f68f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_ObjectProperty_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ObjectProperty,
    ) {
        let mut soon_to_be_end = __vector_layout_f68f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_ObjectProperty>>::destroy_unique_ptr_ObjectProperty_0(
                *__vector_layout_f68f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_f68f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_874ff(this: *mut Self) {
        if !__vector_layout_f68f::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_c5dde(this);
            allocator_traits::<allocator<unique_ptr_ObjectProperty>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_f68f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f68f::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_f68f::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __move_assign_vector_unique_ptr_ObjectProperty_ref(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_874ff(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_f68f::__move_assign_without_allocator(&raw mut (*this).__layout_, &raw mut (*__c).__layout_);
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn __Cr_dtor_d36f2(this: *mut Self) {
        vector_unique_ptr_StructProperty___destroy_vector::__Cr_call_54cb1(
            &mut vector_unique_ptr_StructProperty___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_d8a11(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_StructProperty_ptr(
            this,
            __vector_layout_20c7::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_StructProperty_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_StructProperty,
    ) {
        let mut soon_to_be_end = __vector_layout_20c7::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_StructProperty>>::destroy_unique_ptr_StructProperty_0(
                *__vector_layout_20c7::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_20c7::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn __Cr_dtor_b54a6(this: *mut Self) {
        vector_TypedObject___destroy_vector::__Cr_call_faf03(&mut vector_TypedObject___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn op_assign_vector_TypedObject_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_TypedObject_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn push_back_TypedObject_ref(this: *mut Self, __x: *mut TypedObject) {
        Self::emplace_back_TypedObject(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_d5e66(this: *mut Self) {
        Self::__base_destruct_at_end_TypedObject_ptr(
            this,
            __vector_layout_TypedObject_9409::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_TypedObject_ptr(this: *mut Self, __new_last: *mut TypedObject) {
        let mut soon_to_be_end = __vector_layout_TypedObject_9409::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TypedObject>>::destroy_TypedObject_0(
                *__vector_layout_TypedObject_9409::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_TypedObject_9409::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_e27d7(this: *mut Self) {
        if !__vector_layout_TypedObject_9409::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_d5e66(this);
            allocator_traits::<allocator<TypedObject>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_TypedObject_9409::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TypedObject_9409::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_TypedObject_9409::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __move_assign_vector_TypedObject_ref(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_e27d7(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_TypedObject_9409::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_TypedObject(this: *mut Self, __args: *mut TypedObject) -> *mut TypedObject {
        rt::local!(v, __Cr___split_buffer_03b59<TypedObject>);
        __Cr___split_buffer_03b59::<TypedObject>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TypedObject_9409::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_95c8::end(v as *mut __split_buffer_size_layout_95c8);
        allocator_traits::<allocator<TypedObject>>::construct_TypedObject_TypedObject_0(
            *__vector_layout_TypedObject_9409::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_95c8::__set_sentinel(v as *mut __split_buffer_size_layout_95c8, end);
        __vector_layout_TypedObject_9409::__relocate___split_buffer_TypedObject_11b7_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_TypedObject(this: *mut Self, __args: *mut TypedObject) -> *mut TypedObject {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TypedObject>>::construct_TypedObject_TypedObject_0(
                *__vector_layout_TypedObject_9409::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TypedObject_9409::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_TypedObject_9409::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_TypedObject(this, __args);
        }
        __vector_layout_TypedObject_9409::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}
