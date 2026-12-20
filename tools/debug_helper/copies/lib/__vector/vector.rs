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
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::stdexcept::__Cr___throw_length_error_i8_ptr_ab1ed;
use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_InstanceType_ptr, __wrap_iter_ObjectProperty_ptr_ptr, __wrap_iter_StructProperty_ptr_ptr,
    __wrap_iter_TypedObject_ptr, __wrap_iter_unique_ptr_ObjectProperty_ptr, __wrap_iter_unique_ptr_StructProperty_ptr,
};
use crate::tools::debug_helper::copies::lib::__memory::allocator_traits::{
    allocator_traits_1329, allocator_traits_7979, allocator_traits_allocator_InstanceType,
    allocator_traits_allocator_ObjectProperty_ptr, allocator_traits_allocator_StructProperty_ptr,
    allocator_traits_allocator_TypedObject,
};
use crate::tools::debug_helper::copies::lib::__memory::pointer_traits::{
    __to_address_InstanceType, __to_address_ObjectProperty_ptr, __to_address_StructProperty_ptr,
    __to_address_TypedObject, __to_address_unique_ptr_ObjectProperty, __to_address_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::copies::lib::__split_buffer::{
    __split_buffer_4704, __split_buffer_574b, __split_buffer_9dcd, __split_buffer_InstanceType_9379,
    __split_buffer_TypedObject_11b7, __split_buffer_d456, __split_buffer_size_layout_1534,
    __split_buffer_size_layout_2839, __split_buffer_size_layout_5572, __split_buffer_size_layout_95c8,
    __split_buffer_size_layout_d70c, __split_buffer_size_layout_ecee,
};
use crate::tools::debug_helper::copies::lib::__vector::layout::{
    __vector_layout_20c7, __vector_layout_InstanceType_3549, __vector_layout_TypedObject_9409, __vector_layout_b478,
    __vector_layout_eb90, __vector_layout_f68f,
};
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_ObjectProperty {
    pub __layout_: __vector_layout_f68f,
}

impl rt::Destroy for vector_unique_ptr_ObjectProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_ObjectProperty) { vector_unique_ptr_ObjectProperty::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_StructProperty {
    pub __layout_: __vector_layout_20c7,
}

impl rt::Destroy for vector_unique_ptr_StructProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_StructProperty) { vector_unique_ptr_StructProperty::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ObjectProperty_ptr {
    pub __layout_: __vector_layout_b478,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_StructProperty_ptr {
    pub __layout_: __vector_layout_eb90,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_InstanceType {
    pub __layout_: __vector_layout_InstanceType_3549,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TypedObject {
    pub __layout_: __vector_layout_TypedObject_9409,
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_f68f::new() } }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_20c7::new() } }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_b478::new() } }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_eb90::new() } }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_InstanceType_3549::new() } }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_TypedObject_9409::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_ObjectProperty___destroy_vector {
    pub __vec_: *mut vector_unique_ptr_ObjectProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_StructProperty___destroy_vector {
    pub __vec_: *mut vector_unique_ptr_StructProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ObjectProperty_ptr___destroy_vector {
    pub __vec_: *mut vector_ObjectProperty_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_StructProperty_ptr___destroy_vector {
    pub __vec_: *mut vector_StructProperty_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_InstanceType___destroy_vector {
    pub __vec_: *mut vector_InstanceType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TypedObject___destroy_vector {
    pub __vec_: *mut vector_TypedObject,
}

impl vector_unique_ptr_ObjectProperty___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_unique_ptr_ObjectProperty) -> Self { Self { __vec_: __vec } }
}

impl vector_unique_ptr_StructProperty___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_unique_ptr_StructProperty) -> Self { Self { __vec_: __vec } }
}

impl vector_ObjectProperty_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_ObjectProperty_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_StructProperty_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_StructProperty_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_InstanceType___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_InstanceType) -> Self { Self { __vec_: __vec } }
}

impl vector_TypedObject___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_TypedObject) -> Self { Self { __vec_: __vec } }
}

impl vector_unique_ptr_ObjectProperty___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_f68f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_ObjectProperty::clear((*this).__vec_);
            allocator_traits_1329::deallocate(
                __vector_layout_f68f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f68f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_ObjectProperty::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_StructProperty___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_20c7::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_StructProperty::clear((*this).__vec_);
            allocator_traits_7979::deallocate(
                __vector_layout_20c7::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_20c7::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_StructProperty::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ObjectProperty_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_b478::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ObjectProperty_ptr::clear((*this).__vec_);
            allocator_traits_allocator_ObjectProperty_ptr::deallocate(
                __vector_layout_b478::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b478::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ObjectProperty_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_StructProperty_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_eb90::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_StructProperty_ptr::clear((*this).__vec_);
            allocator_traits_allocator_StructProperty_ptr::deallocate(
                __vector_layout_eb90::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_eb90::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_StructProperty_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_InstanceType___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_InstanceType_3549::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_InstanceType::clear((*this).__vec_);
            allocator_traits_allocator_InstanceType::deallocate(
                __vector_layout_InstanceType_3549::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_InstanceType_3549::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_InstanceType::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TypedObject___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_TypedObject_9409::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TypedObject::clear((*this).__vec_);
            allocator_traits_allocator_TypedObject::deallocate(
                __vector_layout_TypedObject_9409::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TypedObject_9409::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TypedObject::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_ObjectProperty___destroy_vector::call(
            &mut vector_unique_ptr_ObjectProperty___destroy_vector::new(this),
        );
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_StructProperty___destroy_vector::call(
            &mut vector_unique_ptr_StructProperty___destroy_vector::new(this),
        );
    }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ObjectProperty_ptr___destroy_vector::call(&mut vector_ObjectProperty_ptr___destroy_vector::new(this));
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_StructProperty_ptr___destroy_vector::call(&mut vector_StructProperty_ptr___destroy_vector::new(this));
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_InstanceType___destroy_vector::call(&mut vector_InstanceType___destroy_vector::new(this));
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_TypedObject___destroy_vector::call(&mut vector_TypedObject___destroy_vector::new(this));
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign(this, __x, rt::zeroed!(true_type));
        this
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign(this, __x, rt::zeroed!(true_type));
        this
    }
}

impl vector_unique_ptr_ObjectProperty {
    //
    // Iterators
    //
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_unique_ptr_ObjectProperty_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_ObjectProperty_ptr_0(__vector_layout_f68f::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_unique_ptr_StructProperty_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_StructProperty_ptr_0(__vector_layout_20c7::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_InstanceType_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_InstanceType_ptr_0(__vector_layout_InstanceType_3549::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_TypedObject_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TypedObject_ptr_0(__vector_layout_TypedObject_9409::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_unique_ptr_ObjectProperty_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_ObjectProperty_ptr_0(__vector_layout_f68f::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_unique_ptr_StructProperty_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_StructProperty_ptr_0(__vector_layout_20c7::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_ObjectProperty_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_ObjectProperty_ptr_ptr_0(__vector_layout_b478::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_StructProperty_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_StructProperty_ptr_ptr_0(__vector_layout_eb90::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_InstanceType_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_InstanceType_ptr_0(__vector_layout_InstanceType_3549::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_TypedObject_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TypedObject_ptr_0(__vector_layout_TypedObject_9409::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_unique_ptr_ObjectProperty {
    //
    // [vector.capacity], capacity
    //
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_f68f::__size(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_20c7::__size(&raw const (*this).__layout_) }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_b478::__size(&raw const (*this).__layout_) }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_eb90::__size(&raw const (*this).__layout_) }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_InstanceType_3549::__size(&raw const (*this).__layout_)
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_TypedObject_9409::__size(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_f68f::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_20c7::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_b478::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_eb90::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_InstanceType_3549::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_TypedObject_9409::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_f68f::__empty(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_20c7::__empty(&raw const (*this).__layout_) }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_b478::__empty(&raw const (*this).__layout_) }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_eb90::__empty(&raw const (*this).__layout_) }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_InstanceType_3549::__empty(&raw const (*this).__layout_)
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_TypedObject_9409::__empty(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_1329::max_size_5100(*__vector_layout_f68f::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_7979::max_size_8914(*__vector_layout_20c7::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_ObjectProperty_ptr::max_size_allocator_ObjectProperty_ptr_0(
            *__vector_layout_b478::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_StructProperty_ptr::max_size_allocator_StructProperty_ptr_0(
            *__vector_layout_eb90::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_InstanceType::max_size_allocator_InstanceType_0(
            *__vector_layout_InstanceType_3549::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_TypedObject::max_size_allocator_TypedObject_0(
            *__vector_layout_TypedObject_9409::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_unique_ptr_ObjectProperty {
    //
    // element access
    //
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut unique_ptr_ObjectProperty {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_f68f::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut InstanceType {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_InstanceType_3549::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut unique_ptr_ObjectProperty {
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

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut unique_ptr_StructProperty {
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

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut ObjectProperty {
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

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut StructProperty {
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

impl vector_InstanceType {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut InstanceType {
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

impl vector_TypedObject {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut TypedObject {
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

impl vector_ObjectProperty_ptr {
    //
    // [vector.data], data access
    //
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut ObjectProperty {
        __vector_layout_b478::__data(&raw mut (*this).__layout_)
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut StructProperty {
        __vector_layout_eb90::__data(&raw mut (*this).__layout_)
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut unique_ptr_ObjectProperty) {
        Self::emplace_back_unique_ptr_ObjectProperty(this, __x);
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut unique_ptr_StructProperty) {
        Self::emplace_back_unique_ptr_StructProperty(this, __x);
    }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut *mut ObjectProperty) {
        Self::emplace_back_ObjectProperty_ptr(this, __x);
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut *mut StructProperty) {
        Self::emplace_back_StructProperty_ptr(this, __x);
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut InstanceType) { Self::emplace_back_InstanceType(this, __x); }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut TypedObject) { Self::emplace_back_TypedObject(this, __x); }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_unique_ptr_ObjectProperty(
        this: *mut Self,
        __args: *mut unique_ptr_ObjectProperty,
    ) {
        let mut tx = vector_unique_ptr_ObjectProperty__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_1329::construct_89c7(
            *__vector_layout_f68f::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_ObjectProperty(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_unique_ptr_StructProperty(
        this: *mut Self,
        __args: *mut unique_ptr_StructProperty,
    ) {
        let mut tx = vector_unique_ptr_StructProperty__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_7979::construct_6781(
            *__vector_layout_20c7::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_StructProperty(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_ObjectProperty_ptr(this: *mut Self, __args: *mut *mut ObjectProperty) {
        let mut tx = vector_ObjectProperty_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_ObjectProperty_ptr::construct_37a7(
            *__vector_layout_b478::__alloc(&raw mut (*this).__layout_),
            __to_address_ObjectProperty_ptr(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_StructProperty_ptr(this: *mut Self, __args: *mut *mut StructProperty) {
        let mut tx = vector_StructProperty_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_StructProperty_ptr::construct_e1dc(
            *__vector_layout_eb90::__alloc(&raw mut (*this).__layout_),
            __to_address_StructProperty_ptr(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_InstanceType(this: *mut Self, __args: *mut InstanceType) {
        let mut tx = vector_InstanceType__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_InstanceType::construct_InstanceType_InstanceType_0(
            *__vector_layout_InstanceType_3549::__alloc(&raw mut (*this).__layout_),
            __to_address_InstanceType(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_TypedObject(this: *mut Self, __args: *mut TypedObject) {
        let mut tx = vector_TypedObject__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_TypedObject::construct_TypedObject_TypedObject_0(
            *__vector_layout_TypedObject_9409::__alloc(&raw mut (*this).__layout_),
            __to_address_TypedObject(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_f68f::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_20c7::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_b478::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_eb90::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_InstanceType_3549::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_TypedObject_9409::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut unique_ptr_ObjectProperty,
    ) -> __wrap_iter_unique_ptr_ObjectProperty_ptr {
        __wrap_iter_unique_ptr_ObjectProperty_ptr::new(__p)
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut unique_ptr_StructProperty,
    ) -> __wrap_iter_unique_ptr_StructProperty_ptr {
        __wrap_iter_unique_ptr_StructProperty_ptr::new(__p)
    }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut *mut ObjectProperty) -> __wrap_iter_ObjectProperty_ptr_ptr {
        __wrap_iter_ObjectProperty_ptr_ptr::new(__p)
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut *mut StructProperty) -> __wrap_iter_StructProperty_ptr_ptr {
        __wrap_iter_StructProperty_ptr_ptr::new(__p)
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut InstanceType) -> __wrap_iter_InstanceType_ptr {
        __wrap_iter_InstanceType_ptr::new(__p)
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut TypedObject) -> __wrap_iter_TypedObject_ptr {
        __wrap_iter_TypedObject_ptr::new(__p)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_ObjectProperty__ConstructTransaction {
    pub __v_: *mut vector_unique_ptr_ObjectProperty,
    pub __pos_: *mut unique_ptr_ObjectProperty,
    pub __new_end_: *const unique_ptr_ObjectProperty,
}

impl rt::Destroy for vector_unique_ptr_ObjectProperty__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_ObjectProperty__ConstructTransaction) {
        vector_unique_ptr_ObjectProperty__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_StructProperty__ConstructTransaction {
    pub __v_: *mut vector_unique_ptr_StructProperty,
    pub __pos_: *mut unique_ptr_StructProperty,
    pub __new_end_: *const unique_ptr_StructProperty,
}

impl rt::Destroy for vector_unique_ptr_StructProperty__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_StructProperty__ConstructTransaction) {
        vector_unique_ptr_StructProperty__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ObjectProperty_ptr__ConstructTransaction {
    pub __v_: *mut vector_ObjectProperty_ptr,
    pub __pos_: *mut *mut ObjectProperty,
    pub __new_end_: *const *mut ObjectProperty,
}

impl rt::Destroy for vector_ObjectProperty_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ObjectProperty_ptr__ConstructTransaction) {
        vector_ObjectProperty_ptr__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_StructProperty_ptr__ConstructTransaction {
    pub __v_: *mut vector_StructProperty_ptr,
    pub __pos_: *mut *mut StructProperty,
    pub __new_end_: *const *mut StructProperty,
}

impl rt::Destroy for vector_StructProperty_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_StructProperty_ptr__ConstructTransaction) {
        vector_StructProperty_ptr__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_InstanceType__ConstructTransaction {
    pub __v_: *mut vector_InstanceType,
    pub __pos_: *mut InstanceType,
    pub __new_end_: *const InstanceType,
}

impl rt::Destroy for vector_InstanceType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_InstanceType__ConstructTransaction) {
        vector_InstanceType__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TypedObject__ConstructTransaction {
    pub __v_: *mut vector_TypedObject,
    pub __pos_: *mut TypedObject,
    pub __new_end_: *const TypedObject,
}

impl rt::Destroy for vector_TypedObject__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TypedObject__ConstructTransaction) {
        vector_TypedObject__ConstructTransaction::dtor(this)
    }
}

impl vector_unique_ptr_ObjectProperty__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_unique_ptr_ObjectProperty, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_f68f::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<unique_ptr_ObjectProperty>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_unique_ptr_StructProperty__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_unique_ptr_StructProperty, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_20c7::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<unique_ptr_StructProperty>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_ObjectProperty_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_ObjectProperty_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_b478::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<*mut ObjectProperty>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_StructProperty_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_StructProperty_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_eb90::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<*mut StructProperty>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_InstanceType__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_InstanceType, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_InstanceType_3549::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<InstanceType>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_TypedObject__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_TypedObject, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_TypedObject_9409::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<TypedObject>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_unique_ptr_ObjectProperty__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_f68f::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const unique_ptr_ObjectProperty != (*this).__new_end_ {}
    }
}

impl vector_unique_ptr_StructProperty__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_20c7::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const unique_ptr_StructProperty != (*this).__new_end_ {}
    }
}

impl vector_ObjectProperty_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_b478::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const *mut ObjectProperty != (*this).__new_end_ {}
    }
}

impl vector_StructProperty_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_eb90::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const *mut StructProperty != (*this).__new_end_ {}
    }
}

impl vector_InstanceType__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_InstanceType_3549::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const InstanceType != (*this).__new_end_ {}
    }
}

impl vector_TypedObject__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_TypedObject_9409::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const TypedObject != (*this).__new_end_ {}
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_ObjectProperty) {
        let mut soon_to_be_end = __vector_layout_f68f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_1329::destroy_unique_ptr_ObjectProperty_0(
                *__vector_layout_f68f::__alloc(&raw mut (*this).__layout_),
                __to_address_unique_ptr_ObjectProperty(soon_to_be_end),
            );
        }
        __vector_layout_f68f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_StructProperty) {
        let mut soon_to_be_end = __vector_layout_20c7::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_7979::destroy_unique_ptr_StructProperty_0(
                *__vector_layout_20c7::__alloc(&raw mut (*this).__layout_),
                __to_address_unique_ptr_StructProperty(soon_to_be_end),
            );
        }
        __vector_layout_20c7::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *mut ObjectProperty) {
        let mut soon_to_be_end = __vector_layout_b478::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_b478::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *mut StructProperty) {
        let mut soon_to_be_end = __vector_layout_eb90::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_eb90::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut InstanceType) {
        let mut soon_to_be_end = __vector_layout_InstanceType_3549::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_InstanceType_3549::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut TypedObject) {
        let mut soon_to_be_end = __vector_layout_TypedObject_9409::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_TypedObject::destroy_TypedObject_0(
                *__vector_layout_TypedObject_9409::__alloc(&raw mut (*this).__layout_),
                __to_address_TypedObject(soon_to_be_end),
            );
        }
        __vector_layout_TypedObject_9409::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(true_type));
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(true_type));
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn __add_alignment_assumption_unique_ptr_ObjectProperty_ptr_0(
        __p: *mut unique_ptr_ObjectProperty,
    ) -> *mut unique_ptr_ObjectProperty {
        __p
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn __add_alignment_assumption_unique_ptr_StructProperty_ptr_0(
        __p: *mut unique_ptr_StructProperty,
    ) -> *mut unique_ptr_StructProperty {
        __p
    }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_ObjectProperty_ptr_ptr_0(
        __p: *mut *mut ObjectProperty,
    ) -> *mut *mut ObjectProperty {
        __p
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_StructProperty_ptr_ptr_0(
        __p: *mut *mut StructProperty,
    ) -> *mut *mut StructProperty {
        __p
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn __add_alignment_assumption_InstanceType_ptr_0(__p: *mut InstanceType) -> *mut InstanceType { __p }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn __add_alignment_assumption_TypedObject_ptr_0(__p: *mut TypedObject) -> *mut TypedObject { __p }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn __vdeallocate(this: *mut Self) {
        if !__vector_layout_f68f::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::clear(this);
            allocator_traits_1329::deallocate(
                __vector_layout_f68f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f68f::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_f68f::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn __vdeallocate(this: *mut Self) {
        if !__vector_layout_TypedObject_9409::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::clear(this);
            allocator_traits_allocator_TypedObject::deallocate(
                __vector_layout_TypedObject_9409::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TypedObject_9409::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_TypedObject_9409::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }
}

impl vector_unique_ptr_ObjectProperty {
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

impl vector_unique_ptr_StructProperty {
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

impl vector_ObjectProperty_ptr {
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

impl vector_StructProperty_ptr {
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

impl vector_InstanceType {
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

impl vector_TypedObject {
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

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn new_vector_unique_ptr_ObjectProperty_ref(__x: *mut Self) -> Self {
        Self { __layout_: __vector_layout_f68f::new___vector_layout_f68f_ref(&raw mut (*__x).__layout_) }
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn new_vector_unique_ptr_StructProperty_ref(__x: *mut Self) -> Self {
        Self { __layout_: __vector_layout_20c7::new___vector_layout_20c7_ref(&raw mut (*__x).__layout_) }
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn new_vector_TypedObject_ref(__x: *mut Self) -> Self {
        Self {
            __layout_: __vector_layout_TypedObject_9409::new___vector_layout_TypedObject_9409_ref(
                &raw mut (*__x).__layout_,
            ),
        }
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: true_type) {
        Self::__vdeallocate(this);
        Self::__move_assign_alloc(this, __c);
        __vector_layout_f68f::__move_assign_without_allocator(&raw mut (*this).__layout_, &raw mut (*__c).__layout_);
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: true_type) {
        Self::__vdeallocate(this);
        Self::__move_assign_alloc(this, __c);
        __vector_layout_TypedObject_9409::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_unique_ptr_ObjectProperty(
        this: *mut Self,
        __args: *mut unique_ptr_ObjectProperty,
    ) -> *mut unique_ptr_ObjectProperty {
        let mut v = rt::room!(__split_buffer_9dcd);
        __split_buffer_9dcd::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f68f::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1534::end(&raw mut v.base);
        allocator_traits_1329::construct_89c7(
            *__vector_layout_f68f::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_ObjectProperty(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1534::__set_sentinel(&raw mut v.base, end);
        __vector_layout_f68f::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_unique_ptr_StructProperty(
        this: *mut Self,
        __args: *mut unique_ptr_StructProperty,
    ) -> *mut unique_ptr_StructProperty {
        let mut v = rt::room!(__split_buffer_574b);
        __split_buffer_574b::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_20c7::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ecee::end(&raw mut v.base);
        allocator_traits_7979::construct_6781(
            *__vector_layout_20c7::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_StructProperty(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_ecee::__set_sentinel(&raw mut v.base, end);
        __vector_layout_20c7::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_ObjectProperty_ptr(
        this: *mut Self,
        __args: *mut *mut ObjectProperty,
    ) -> *mut *mut ObjectProperty {
        let mut v = rt::room!(__split_buffer_4704);
        __split_buffer_4704::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b478::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d70c::end(&raw mut v.base);
        allocator_traits_allocator_ObjectProperty_ptr::construct_37a7(
            *__vector_layout_b478::__alloc(&raw mut (*this).__layout_),
            __to_address_ObjectProperty_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_d70c::__set_sentinel(&raw mut v.base, end);
        __vector_layout_b478::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_StructProperty_ptr(
        this: *mut Self,
        __args: *mut *mut StructProperty,
    ) -> *mut *mut StructProperty {
        let mut v = rt::room!(__split_buffer_d456);
        __split_buffer_d456::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_eb90::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_2839::end(&raw mut v.base);
        allocator_traits_allocator_StructProperty_ptr::construct_e1dc(
            *__vector_layout_eb90::__alloc(&raw mut (*this).__layout_),
            __to_address_StructProperty_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_2839::__set_sentinel(&raw mut v.base, end);
        __vector_layout_eb90::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_InstanceType(
        this: *mut Self,
        __args: *mut InstanceType,
    ) -> *mut InstanceType {
        let mut v = rt::room!(__split_buffer_InstanceType_9379);
        __split_buffer_InstanceType_9379::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_InstanceType_3549::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5572::end(&raw mut v.base);
        allocator_traits_allocator_InstanceType::construct_InstanceType_InstanceType_0(
            *__vector_layout_InstanceType_3549::__alloc(&raw mut (*this).__layout_),
            __to_address_InstanceType(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5572::__set_sentinel(&raw mut v.base, end);
        __vector_layout_InstanceType_3549::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_TypedObject(this: *mut Self, __args: *mut TypedObject) -> *mut TypedObject {
        let mut v = rt::room!(__split_buffer_TypedObject_11b7);
        __split_buffer_TypedObject_11b7::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TypedObject_9409::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_95c8::end(&raw mut v.base);
        allocator_traits_allocator_TypedObject::construct_TypedObject_TypedObject_0(
            *__vector_layout_TypedObject_9409::__alloc(&raw mut (*this).__layout_),
            __to_address_TypedObject(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_95c8::__set_sentinel(&raw mut v.base, end);
        __vector_layout_TypedObject_9409::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

// This makes the compiler inline `__else()` if `__cond` is known to be false. Currently LLVM doesn't do that without
// the `__builtin_constant_p`, since it considers `__else` unlikely even through it's known to be run.
// See https://llvm.org/PR154292
#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_ae83c(
    __cond: bool,
    __if: vector_unique_ptr_ObjectProperty_emplace_back_unique_ptr_ObjectProperty_Lambda_1088,
    __else: vector_unique_ptr_ObjectProperty_emplace_back_unique_ptr_ObjectProperty_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_ObjectProperty_emplace_back_unique_ptr_ObjectProperty_Lambda_1088::call(&raw const __if);
    } else {
        vector_unique_ptr_ObjectProperty_emplace_back_unique_ptr_ObjectProperty_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_963be(
    __cond: bool,
    __if: vector_TypedObject_emplace_back_TypedObject_Lambda_1088,
    __else: vector_TypedObject_emplace_back_TypedObject_Lambda_1092,
) {
    if __cond {
        vector_TypedObject_emplace_back_TypedObject_Lambda_1088::call(&raw const __if);
    } else {
        vector_TypedObject_emplace_back_TypedObject_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_9b17b(
    __cond: bool,
    __if: vector_StructProperty_ptr_emplace_back_StructProperty_ptr_Lambda_1088,
    __else: vector_StructProperty_ptr_emplace_back_StructProperty_ptr_Lambda_1092,
) {
    if __cond {
        vector_StructProperty_ptr_emplace_back_StructProperty_ptr_Lambda_1088::call(&raw const __if);
    } else {
        vector_StructProperty_ptr_emplace_back_StructProperty_ptr_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a57a3(
    __cond: bool,
    __if: vector_InstanceType_emplace_back_InstanceType_Lambda_1088,
    __else: vector_InstanceType_emplace_back_InstanceType_Lambda_1092,
) {
    if __cond {
        vector_InstanceType_emplace_back_InstanceType_Lambda_1088::call(&raw const __if);
    } else {
        vector_InstanceType_emplace_back_InstanceType_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_938d2(
    __cond: bool,
    __if: vector_unique_ptr_StructProperty_emplace_back_unique_ptr_StructProperty_Lambda_1088,
    __else: vector_unique_ptr_StructProperty_emplace_back_unique_ptr_StructProperty_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_StructProperty_emplace_back_unique_ptr_StructProperty_Lambda_1088::call(&raw const __if);
    } else {
        vector_unique_ptr_StructProperty_emplace_back_unique_ptr_StructProperty_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f8833(
    __cond: bool,
    __if: vector_ObjectProperty_ptr_emplace_back_ObjectProperty_ptr_Lambda_1088,
    __else: vector_ObjectProperty_ptr_emplace_back_ObjectProperty_ptr_Lambda_1092,
) {
    if __cond {
        vector_ObjectProperty_ptr_emplace_back_ObjectProperty_ptr_Lambda_1088::call(&raw const __if);
    } else {
        vector_ObjectProperty_ptr_emplace_back_ObjectProperty_ptr_Lambda_1092::call(&raw const __else);
    }
}

impl vector_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn emplace_back_unique_ptr_ObjectProperty(
        this: *mut Self,
        __args: *mut unique_ptr_ObjectProperty,
    ) -> *mut unique_ptr_ObjectProperty {
        let mut end = __vector_layout_f68f::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_ae83c(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_ObjectProperty_emplace_back_unique_ptr_ObjectProperty_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_ObjectProperty_emplace_back_unique_ptr_ObjectProperty_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_f68f::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn emplace_back_unique_ptr_StructProperty(
        this: *mut Self,
        __args: *mut unique_ptr_StructProperty,
    ) -> *mut unique_ptr_StructProperty {
        let mut end = __vector_layout_20c7::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_938d2(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_StructProperty_emplace_back_unique_ptr_StructProperty_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_StructProperty_emplace_back_unique_ptr_StructProperty_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_20c7::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn emplace_back_ObjectProperty_ptr(
        this: *mut Self,
        __args: *mut *mut ObjectProperty,
    ) -> *mut *mut ObjectProperty {
        let mut end = __vector_layout_b478::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f8833(
            Self::size(this) != Self::capacity(this),
            vector_ObjectProperty_ptr_emplace_back_ObjectProperty_ptr_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_ObjectProperty_ptr_emplace_back_ObjectProperty_ptr_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_b478::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_StructProperty_ptr {
    #[inline]
    pub unsafe fn emplace_back_StructProperty_ptr(
        this: *mut Self,
        __args: *mut *mut StructProperty,
    ) -> *mut *mut StructProperty {
        let mut end = __vector_layout_eb90::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_9b17b(
            Self::size(this) != Self::capacity(this),
            vector_StructProperty_ptr_emplace_back_StructProperty_ptr_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_StructProperty_ptr_emplace_back_StructProperty_ptr_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_eb90::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_InstanceType {
    #[inline]
    pub unsafe fn emplace_back_InstanceType(this: *mut Self, __args: *mut InstanceType) -> *mut InstanceType {
        let mut end = __vector_layout_InstanceType_3549::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a57a3(
            Self::size(this) != Self::capacity(this),
            vector_InstanceType_emplace_back_InstanceType_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_InstanceType_emplace_back_InstanceType_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_InstanceType_3549::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_TypedObject {
    #[inline]
    pub unsafe fn emplace_back_TypedObject(this: *mut Self, __args: *mut TypedObject) -> *mut TypedObject {
        let mut end = __vector_layout_TypedObject_9409::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_963be(
            Self::size(this) != Self::capacity(this),
            vector_TypedObject_emplace_back_TypedObject_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_TypedObject_emplace_back_TypedObject_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_TypedObject_9409::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_StructProperty_emplace_back_unique_ptr_StructProperty_Lambda_1088 {
    pub __args: *mut unique_ptr_StructProperty,
    pub this_: *mut vector_unique_ptr_StructProperty,
    pub __end: *mut *mut unique_ptr_StructProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_InstanceType_emplace_back_InstanceType_Lambda_1088 {
    pub __args: *mut InstanceType,
    pub this_: *mut vector_InstanceType,
    pub __end: *mut *mut InstanceType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_ObjectProperty_emplace_back_unique_ptr_ObjectProperty_Lambda_1088 {
    pub __args: *mut unique_ptr_ObjectProperty,
    pub this_: *mut vector_unique_ptr_ObjectProperty,
    pub __end: *mut *mut unique_ptr_ObjectProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TypedObject_emplace_back_TypedObject_Lambda_1088 {
    pub __args: *mut TypedObject,
    pub this_: *mut vector_TypedObject,
    pub __end: *mut *mut TypedObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_StructProperty_ptr_emplace_back_StructProperty_ptr_Lambda_1088 {
    pub __args: *mut *mut StructProperty,
    pub this_: *mut vector_StructProperty_ptr,
    pub __end: *mut *mut *mut StructProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ObjectProperty_ptr_emplace_back_ObjectProperty_ptr_Lambda_1088 {
    pub __args: *mut *mut ObjectProperty,
    pub this_: *mut vector_ObjectProperty_ptr,
    pub __end: *mut *mut *mut ObjectProperty,
}

impl vector_unique_ptr_ObjectProperty_emplace_back_unique_ptr_ObjectProperty_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_ObjectProperty::__emplace_back_assume_capacity_unique_ptr_ObjectProperty(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_unique_ptr_StructProperty_emplace_back_unique_ptr_StructProperty_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_StructProperty::__emplace_back_assume_capacity_unique_ptr_StructProperty(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_ObjectProperty_ptr_emplace_back_ObjectProperty_ptr_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_ObjectProperty_ptr::__emplace_back_assume_capacity_ObjectProperty_ptr((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_StructProperty_ptr_emplace_back_StructProperty_ptr_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_StructProperty_ptr::__emplace_back_assume_capacity_StructProperty_ptr((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_InstanceType_emplace_back_InstanceType_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_InstanceType::__emplace_back_assume_capacity_InstanceType((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_TypedObject_emplace_back_TypedObject_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_TypedObject::__emplace_back_assume_capacity_TypedObject((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_StructProperty_emplace_back_unique_ptr_StructProperty_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_StructProperty,
    pub __args: *mut unique_ptr_StructProperty,
    pub this_: *mut vector_unique_ptr_StructProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_InstanceType_emplace_back_InstanceType_Lambda_1092 {
    pub __end: *mut *mut InstanceType,
    pub __args: *mut InstanceType,
    pub this_: *mut vector_InstanceType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_ObjectProperty_emplace_back_unique_ptr_ObjectProperty_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_ObjectProperty,
    pub __args: *mut unique_ptr_ObjectProperty,
    pub this_: *mut vector_unique_ptr_ObjectProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TypedObject_emplace_back_TypedObject_Lambda_1092 {
    pub __end: *mut *mut TypedObject,
    pub __args: *mut TypedObject,
    pub this_: *mut vector_TypedObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_StructProperty_ptr_emplace_back_StructProperty_ptr_Lambda_1092 {
    pub __end: *mut *mut *mut StructProperty,
    pub __args: *mut *mut StructProperty,
    pub this_: *mut vector_StructProperty_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ObjectProperty_ptr_emplace_back_ObjectProperty_ptr_Lambda_1092 {
    pub __end: *mut *mut *mut ObjectProperty,
    pub __args: *mut *mut ObjectProperty,
    pub this_: *mut vector_ObjectProperty_ptr,
}

impl vector_unique_ptr_ObjectProperty_emplace_back_unique_ptr_ObjectProperty_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_ObjectProperty::__emplace_back_slow_path_unique_ptr_ObjectProperty(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_unique_ptr_StructProperty_emplace_back_unique_ptr_StructProperty_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_StructProperty::__emplace_back_slow_path_unique_ptr_StructProperty(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_ObjectProperty_ptr_emplace_back_ObjectProperty_ptr_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_ObjectProperty_ptr::__emplace_back_slow_path_ObjectProperty_ptr((*this).this_, (*this).__args);
    }
}

impl vector_StructProperty_ptr_emplace_back_StructProperty_ptr_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_StructProperty_ptr::__emplace_back_slow_path_StructProperty_ptr((*this).this_, (*this).__args);
    }
}

impl vector_InstanceType_emplace_back_InstanceType_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_InstanceType::__emplace_back_slow_path_InstanceType((*this).this_, (*this).__args);
    }
}

impl vector_TypedObject_emplace_back_TypedObject_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_TypedObject::__emplace_back_slow_path_TypedObject((*this).this_, (*this).__args);
    }
}
