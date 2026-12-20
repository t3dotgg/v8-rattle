// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/list

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::test_::common::copies::lib::__memory::allocation_guard::{__allocation_guard_25a0, __allocation_guard_fb3b};
use crate::test_::common::copies::lib::__memory::allocator::{allocator___list_node_vector_u16_void_ptr, allocator_c02a};
use crate::test_::common::copies::lib::__memory::allocator_traits::{allocator_traits_7cab, allocator_traits_7fbd};
use crate::test_::common::copies::lib::__memory::construct_at::{
    __construct_at_1233, __construct_at_dfbb, __destroy_at___list_node_vector_u16_void_ptr,
};
use crate::test_::common::copies::lib::__memory::pointer_traits::{
    pointer_traits_21a8, pointer_traits_4c6e, pointer_traits_92e8, pointer_traits_const_pair_i8_const_i8_ptr_ptr,
    pointer_traits_fc47,
};
use crate::test_::common::copies::lib::__utility::pair::pair_i8_const_i8_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_pair_i8_const_i8_ptr_void_ptr {
    pub __prev_: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
    pub __next_: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_vector_u16_void_ptr {
    pub __prev_: *mut __list_node_base_vector_u16_void_ptr,
    pub __next_: *mut __list_node_base_vector_u16_void_ptr,
}

impl __list_node_base_pair_i8_const_i8_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_vector_u16_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }
}

impl __list_node_base_pair_i8_const_i8_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_vector_u16_void_ptr {
    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }
}

impl __list_node_base_pair_i8_const_i8_ptr_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_4c6e::pointer_to(this) }
}

impl __list_node_base_vector_u16_void_ptr {
    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_fc47::pointer_to(this) }
}

impl __list_node_base_pair_i8_const_i8_ptr_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_pair_i8_const_i8_ptr_void_ptr {
        pointer_traits_92e8::pointer_to(this as *mut __list_node_pair_i8_const_i8_ptr_void_ptr)
    }
}

impl __list_node_base_vector_u16_void_ptr {
    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_vector_u16_void_ptr {
        pointer_traits_21a8::pointer_to(this as *mut __list_node_vector_u16_void_ptr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_pair_i8_const_i8_ptr_void_ptr {
    pub base: __list_node_base_pair_i8_const_i8_ptr_void_ptr,
    pub __value_: pair_i8_const_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_vector_u16_void_ptr {
    pub base: __list_node_base_vector_u16_void_ptr,
    pub __value_: __Cr_vector_u16_afb8d,
}

impl __list_node_pair_i8_const_i8_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_i8_const_i8_ptr { &raw mut (*this).__value_ }
}

impl __list_node_vector_u16_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut __Cr_vector_u16_afb8d { &raw mut (*this).__value_ }
}

impl __list_node_pair_i8_const_i8_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
        __next: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
    ) -> Self {
        Self {
            base: __list_node_base_pair_i8_const_i8_ptr_void_ptr::new(__prev, __next),
            __value_: rt::room!(pair_i8_const_i8_ptr),
        }
    }
}

impl __list_node_vector_u16_void_ptr {
    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_vector_u16_void_ptr,
        __next: *mut __list_node_base_vector_u16_void_ptr,
    ) -> Self {
        Self {
            base: __list_node_base_vector_u16_void_ptr::new(__prev, __next),
            __value_: rt::room!(__Cr_vector_u16_afb8d),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __list_node_pair_i8_const_i8_ptr_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr {
        pointer_traits_4c6e::pointer_to(this as *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr)
    }
}

impl __list_node_vector_u16_void_ptr {
    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_vector_u16_void_ptr {
        pointer_traits_fc47::pointer_to(this as *mut __list_node_base_vector_u16_void_ptr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_pair_i8_const_i8_ptr_void_ptr {
    pub __ptr_: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
}

impl __list_iterator_pair_i8_const_i8_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr) -> Self { Self { __ptr_: __p } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_pair_i8_const_i8_ptr_void_ptr {
    pub __ptr_: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
}

impl __list_const_iterator_pair_i8_const_i8_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_pair_i8_const_i8_ptr_void_ptr) -> Self { Self { __ptr_: __p.__ptr_ } }

    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_i8_const_i8_ptr {
        pointer_traits_const_pair_i8_const_i8_ptr_ptr::pointer_to(
            __list_node_pair_i8_const_i8_ptr_void_ptr::__get_value(
                __list_node_base_pair_i8_const_i8_ptr_void_ptr::__as_node(self.__ptr_),
            ),
        )
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq(
    __x: __list_const_iterator_pair_i8_const_i8_ptr_void_ptr,
    __y: __list_const_iterator_pair_i8_const_i8_ptr_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne(
    __x: __list_const_iterator_pair_i8_const_i8_ptr_void_ptr,
    __y: __list_const_iterator_pair_i8_const_i8_ptr_void_ptr,
) -> bool {
    !op_eq(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_de39 {
    pub __end_: __list_node_base_pair_i8_const_i8_ptr_void_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_vector_u16_allocator_vector_u16 {
    pub __end_: __list_node_base_vector_u16_void_ptr,
    pub __size_: usize,
}

impl __list_imp_de39 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr {
        pointer_traits_4c6e::pointer_to(
            &raw const (*this).__end_ as *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
        )
    }
}

impl __list_imp_vector_u16_allocator_vector_u16 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_vector_u16_void_ptr {
        pointer_traits_fc47::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_vector_u16_void_ptr)
    }
}

impl __list_imp_de39 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_vector_u16_allocator_vector_u16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __list_imp_de39 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_pair_i8_const_i8_ptr_void_ptr {
        __list_iterator_pair_i8_const_i8_ptr_void_ptr::new((*this).__end_.__next_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_pair_i8_const_i8_ptr_void_ptr {
        __list_iterator_pair_i8_const_i8_ptr_void_ptr::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn __create_node_pair_i8_const_i8_ptr(
        this: *mut Self,
        __prev: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
        __next: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
        __args: *mut pair_i8_const_i8_ptr,
    ) -> *mut __list_node_pair_i8_const_i8_ptr_void_ptr {
        let mut guard = rt::room!(__allocation_guard_fb3b);
        __allocation_guard_fb3b::ctor_feb9(&raw mut guard, *(this as *mut allocator_c02a), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_1233(__allocation_guard_fb3b::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_7fbd::construct_54e6(
            *(this as *mut allocator_c02a),
            __list_node_pair_i8_const_i8_ptr_void_ptr::__get_value(__allocation_guard_fb3b::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_fb3b::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_vector_u16_allocator_vector_u16 {
    #[inline]
    pub unsafe fn __create_node_vector_u16(
        this: *mut Self,
        __prev: *mut __list_node_base_vector_u16_void_ptr,
        __next: *mut __list_node_base_vector_u16_void_ptr,
        __args: *mut __Cr_vector_u16_afb8d,
    ) -> *mut __list_node_vector_u16_void_ptr {
        let mut guard = rt::room!(__allocation_guard_25a0);
        __allocation_guard_25a0::ctor_2d3e(
            &raw mut guard,
            *(this as *mut allocator___list_node_vector_u16_void_ptr),
            1,
        );
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_dfbb(__allocation_guard_25a0::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_7cab::construct_vector_u16_vector_u16_0(
            *(this as *mut allocator___list_node_vector_u16_void_ptr),
            __list_node_vector_u16_void_ptr::__get_value(__allocation_guard_25a0::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_25a0::__release_ptr(&raw mut guard)
    }
}

impl __list_imp_de39 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_pair_i8_const_i8_ptr_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_7fbd::deallocate(this as *mut allocator_c02a, __node, 1);
    }
}

impl __list_imp_vector_u16_allocator_vector_u16 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_vector_u16_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_7cab::destroy_vector_u16_0(
            *(this as *mut allocator___list_node_vector_u16_void_ptr),
            __list_node_vector_u16_void_ptr::__get_value(__node),
        );
        __destroy_at___list_node_vector_u16_void_ptr(__node);
        allocator_traits_7cab::deallocate(this as *mut allocator___list_node_vector_u16_void_ptr, __node, 1);
    }
}

impl __list_imp_de39 {
    // Unlink nodes [__f, __l]
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
        __l: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_vector_u16_allocator_vector_u16 {
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_vector_u16_void_ptr,
        __l: *mut __list_node_base_vector_u16_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl __list_imp_de39 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_pair_i8_const_i8_ptr_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_vector_u16_allocator_vector_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_vector_u16_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }
}

impl __list_imp_de39 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_vector_u16_allocator_vector_u16 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __list_imp_de39 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_pair_i8_const_i8_ptr_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp_vector_u16_allocator_vector_u16 {
    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_vector_u16_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_pair_i8_const_i8_ptr {
    pub base: __list_imp_de39,
}

impl list_pair_i8_const_i8_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_de39::dtor(this as *mut __list_imp_de39); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_vector_u16 {
    pub base: __list_imp_vector_u16_allocator_vector_u16,
}

impl rt::Destroy for list_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_vector_u16) { list_vector_u16::dtor(this) }
}

impl list_vector_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_vector_u16_allocator_vector_u16::dtor(this as *mut __list_imp_vector_u16_allocator_vector_u16);
    }
}

impl list_pair_i8_const_i8_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_de39::ctor(this as *mut __list_imp_de39); }
}

impl list_vector_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_imp_vector_u16_allocator_vector_u16::ctor(this as *mut __list_imp_vector_u16_allocator_vector_u16);
    }
}

impl list_pair_i8_const_i8_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __list_imp_de39::empty(this as *const __list_imp_de39) }
}

impl list_vector_u16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp_vector_u16_allocator_vector_u16::empty(this as *const __list_imp_vector_u16_allocator_vector_u16)
    }
}

impl list_pair_i8_const_i8_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_pair_i8_const_i8_ptr_void_ptr {
        __list_imp_de39::begin(this as *mut __list_imp_de39)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_pair_i8_const_i8_ptr_void_ptr {
        __list_imp_de39::end(this as *mut __list_imp_de39)
    }
}

impl list_vector_u16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut __Cr_vector_u16_afb8d {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:836: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node_vector_u16_void_ptr::__get_value(__list_node_base_vector_u16_void_ptr::__as_node(
            (*this).base.__end_.__prev_,
        ))
    }
}

impl list_pair_i8_const_i8_ptr {
    // Link in nodes [__f, __l] just prior to __p
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
        __f: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
        __l: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }

    // Link in nodes [__f, __l] at the back of the list
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
        __l: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_de39::__end_as_link(this as *const __list_imp_de39);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_vector_u16 {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_vector_u16_void_ptr,
        __l: *mut __list_node_base_vector_u16_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_vector_u16_allocator_vector_u16::__end_as_link(
            this as *const __list_imp_vector_u16_allocator_vector_u16,
        );
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl list_pair_i8_const_i8_ptr {
    pub unsafe fn push_back(this: *mut Self, __x: *mut pair_i8_const_i8_ptr) {
        let node = __list_imp_de39::__create_node_pair_i8_const_i8_ptr(
            this as *mut __list_imp_de39,
            std::ptr::null_mut::<__list_node_base_pair_i8_const_i8_ptr_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_pair_i8_const_i8_ptr_void_ptr>(),
            __x,
        );
        let nl = __list_node_pair_i8_const_i8_ptr_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_vector_u16 {
    pub unsafe fn push_back(this: *mut Self, __x: *mut __Cr_vector_u16_afb8d) {
        let node = __list_imp_vector_u16_allocator_vector_u16::__create_node_vector_u16(
            this as *mut __list_imp_vector_u16_allocator_vector_u16,
            std::ptr::null_mut::<__list_node_base_vector_u16_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_vector_u16_void_ptr>(),
            __x,
        );
        let nl = __list_node_vector_u16_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_pair_i8_const_i8_ptr {
    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_pair_i8_const_i8_ptr_void_ptr, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_de39::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}
