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
use crate::lib::__type_traits::integral_constant::true_type;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::__memory::allocation_guard::__allocation_guard_ca2b;
use crate::src::torque::copies::lib::__memory::allocator::allocator___list_node_Block_void_ptr;
use crate::src::torque::copies::lib::__memory::allocator_traits::allocator_traits_6e03;
use crate::src::torque::copies::lib::__memory::construct_at::{
    __construct_at_b30b, __destroy_at___list_node_Block_void_ptr,
};
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    pointer_traits_3024, pointer_traits___list_node_Block_void_ptr_ptr,
};
use crate::src::torque::copies::lib::__optional::optional::optional_Stack_const_Type_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_Block_void_ptr {
    pub __prev_: *mut __list_node_base_Block_void_ptr,
    pub __next_: *mut __list_node_base_Block_void_ptr,
}

impl __list_node_base_Block_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }

    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }

    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_3024::pointer_to(this) }

    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_Block_void_ptr {
        pointer_traits___list_node_Block_void_ptr_ptr::pointer_to(this as *mut __list_node_Block_void_ptr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_Block_void_ptr {
    pub base: __list_node_base_Block_void_ptr,
    pub __value_: Block,
}

impl __list_node_Block_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut Block { &raw mut (*this).__value_ }

    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_Block_void_ptr,
        __next: *mut __list_node_base_Block_void_ptr,
    ) -> Self {
        Self { base: __list_node_base_Block_void_ptr::new(__prev, __next), __value_: rt::room!(Block) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_Block_void_ptr {
        pointer_traits_3024::pointer_to(this as *mut __list_node_base_Block_void_ptr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_Block_void_ptr {
    pub __ptr_: *mut __list_node_base_Block_void_ptr,
}

impl __list_iterator_Block_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_Block_void_ptr) -> Self { Self { __ptr_: __p } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator_Block_void_ptr {
    pub __ptr_: *mut __list_node_base_Block_void_ptr,
}

impl __list_const_iterator_Block_void_ptr {
    #[inline]
    pub unsafe fn new(__p: __list_iterator_Block_void_ptr) -> Self { Self { __ptr_: __p.__ptr_ } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_Block_allocator_Block {
    pub __end_: __list_node_base_Block_void_ptr,
    pub __size_: usize,
}

impl rt::Destroy for __list_imp_Block_allocator_Block {
    #[inline(always)]
    unsafe fn destroy(this: *mut __list_imp_Block_allocator_Block) { __list_imp_Block_allocator_Block::dtor(this) }
}

impl __list_imp_Block_allocator_Block {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_Block_void_ptr {
        pointer_traits_3024::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_Block_void_ptr)
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_Block_void_ptr {
        __list_iterator_Block_void_ptr::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(true_type));
    }

    #[inline]
    pub unsafe fn __create_node_fe6f(
        this: *mut Self,
        __prev: *mut __list_node_base_Block_void_ptr,
        __next: *mut __list_node_base_Block_void_ptr,
        __args: *mut *mut ControlFlowGraph,
        __args_4: *mut usize,
        __args_5: *mut optional_Stack_const_Type_ptr,
        __args_6: *mut bool,
    ) -> *mut __list_node_Block_void_ptr {
        let mut guard = rt::room!(__allocation_guard_ca2b);
        __allocation_guard_ca2b::ctor_f23e(&raw mut guard, *(this as *mut allocator___list_node_Block_void_ptr), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_b30b(__allocation_guard_ca2b::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_6e03::construct_Block_52c5(
            *(this as *mut allocator___list_node_Block_void_ptr),
            __list_node_Block_void_ptr::__get_value(__allocation_guard_ca2b::__get(&raw const guard)),
            *__args,
            *__args_4,
            __args_5,
            __args_6,
        );
        __allocation_guard_ca2b::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_Block_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_6e03::destroy_Block_0(
            *(this as *mut allocator___list_node_Block_void_ptr),
            __list_node_Block_void_ptr::__get_value(__node),
        );
        __destroy_at___list_node_Block_void_ptr(__node);
        allocator_traits_6e03::deallocate(this as *mut allocator___list_node_Block_void_ptr, __node, 1);
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}

    // Unlink nodes [__f, __l]
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base_Block_void_ptr, __l: *mut __list_node_base_Block_void_ptr) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_Block_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }

    #[inline]
    pub unsafe fn ctor_allocator___list_node_Block_void_ptr_ref(
        this: *mut Self,
        __a: allocator___list_node_Block_void_ptr,
    ) {
        __list_node_base_Block_void_ptr::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }

    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }

    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base_Block_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_Block {
    pub base: __list_imp_Block_allocator_Block,
}

impl rt::Destroy for list_Block {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_Block) { list_Block::dtor(this) }
}

impl list_Block {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __list_imp_Block_allocator_Block::dtor(this as *mut __list_imp_Block_allocator_Block);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_imp_Block_allocator_Block::ctor(this as *mut __list_imp_Block_allocator_Block);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp_Block_allocator_Block::empty(this as *const __list_imp_Block_allocator_Block)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_Block_void_ptr {
        __list_imp_Block_allocator_Block::end(this as *mut __list_imp_Block_allocator_Block)
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Block {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:836: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node_Block_void_ptr::__get_value(__list_node_base_Block_void_ptr::__as_node((*this).base.__end_.__prev_))
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        __list_imp_Block_allocator_Block::clear(this as *mut __list_imp_Block_allocator_Block);
    }

    // Link in nodes [__f, __l] just prior to __p
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base_Block_void_ptr,
        __f: *mut __list_node_base_Block_void_ptr,
        __l: *mut __list_node_base_Block_void_ptr,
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
        __f: *mut __list_node_base_Block_void_ptr,
        __l: *mut __list_node_base_Block_void_ptr,
    ) {
        (*__l).__next_ =
            __list_imp_Block_allocator_Block::__end_as_link(this as *const __list_imp_Block_allocator_Block);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }

    #[inline]
    pub unsafe fn ctor_list_Block_ref(this: *mut Self, __c: *mut Self) {
        __list_imp_Block_allocator_Block::ctor_allocator___list_node_Block_void_ptr_ref(
            this as *mut __list_imp_Block_allocator_Block,
            *(&raw mut (*__c).base as *mut allocator___list_node_Block_void_ptr),
        );
        Self::splice(this, __list_const_iterator_Block_void_ptr::new(Self::end(this)), __c);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __c: *mut Self) -> *mut Self {
        Self::__move_assign(this, __c, rt::zeroed!(true_type));
        this
    }

    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: true_type) {
        Self::clear(this);
        __list_imp_Block_allocator_Block::__move_assign_alloc(
            this as *mut __list_imp_Block_allocator_Block,
            __c as *mut __list_imp_Block_allocator_Block,
        );
        Self::splice(this, __list_const_iterator_Block_void_ptr::new(Self::end(this)), __c);
    }

    pub unsafe fn emplace_back_e803(
        this: *mut Self,
        __args: *mut *mut ControlFlowGraph,
        __args_2: *mut usize,
        __args_3: *mut optional_Stack_const_Type_ptr,
        __args_4: *mut bool,
    ) -> *mut Block {
        let node = __list_imp_Block_allocator_Block::__create_node_fe6f(
            this as *mut __list_imp_Block_allocator_Block,
            std::ptr::null_mut::<__list_node_base_Block_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_Block_void_ptr>(),
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        let nl = __list_node_Block_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_Block_void_ptr::__get_value(node)
    }

    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator_Block_void_ptr, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_Block_allocator_Block::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}
