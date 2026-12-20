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

use crate::lib::__memory::allocation_guard::__allocation_guard_25a0;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits_7cab;
use crate::lib::__memory::construct_at::{__Cr___construct_at_T_T_T_43_e1d4b, __Cr___destroy_at_T_58_6f259};
use crate::lib::__memory::pointer_traits::pointer_traits_const_pair_i8_const_i8_ptr_ptr;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_u16;
use crate::lib::list::{
    __list_const_iterator_pair_i8_const_i8_ptr_void_ptr, __list_imp_vector_u16_allocator_vector_u16, __list_node,
    __list_node_base, __list_node_base_pair_i8_const_i8_ptr_void_ptr, __list_node_pair_i8_const_i8_ptr_void_ptr,
    list_vector_u16,
};

impl __list_const_iterator_pair_i8_const_i8_ptr_void_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair<i8, *const i8> {
        pointer_traits_const_pair_i8_const_i8_ptr_ptr::pointer_to(
            __list_node_pair_i8_const_i8_ptr_void_ptr::__get_value(
                __list_node_base_pair_i8_const_i8_ptr_void_ptr::__as_node(self.__ptr_),
            ),
        )
    }
}

impl __list_imp_vector_u16_allocator_vector_u16 {
    #[inline]
    pub unsafe fn __create_node_vector_u16(
        this: *mut Self,
        __prev: *mut __list_node_base<vector_u16>,
        __next: *mut __list_node_base<vector_u16>,
        __args: *mut vector_u16,
    ) -> *mut __list_node<vector_u16> {
        rt::local!(guard, __allocation_guard_25a0);
        __allocation_guard_25a0::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<vector_u16>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<vector_u16>(__allocation_guard_25a0::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_7cab::__Cr_construct_T_T_T_361_26b4f::<u16>(
            allocator::<__list_node<vector_u16>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<vector_u16>::__get_value(__allocation_guard_25a0::__get(guard)),
            __args,
        );
        __allocation_guard_25a0::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_vector_u16_void_ptr_ptr(
        this: *mut Self,
        __node: *mut __list_node<vector_u16>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_7cab::__Cr_destroy_T_T_372_1c663::<u16>(
            allocator::<__list_node<vector_u16>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<vector_u16>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<vector_u16>(__node);
        allocator_traits_7cab::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node<vector_u16>>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_7abcf(this: *mut Self) { Self::__Cr_clear_c0d3f(this); }

    pub unsafe fn __Cr_clear_c0d3f(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<vector_u16>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_vector_u16_void_ptr_ptr(this, np);
            }
        }
    }
}

impl rt::Destroy for list_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_vector_u16) { list_vector_u16::__Cr_dtor_45196(this) }
}

impl list_vector_u16 {
    #[inline]
    pub unsafe fn __Cr_dtor_45196(this: *mut Self) {
        __list_imp_vector_u16_allocator_vector_u16::__Cr_dtor_7abcf(
            this as *mut __list_imp_vector_u16_allocator_vector_u16,
        );
    }

    pub unsafe fn push_back_vector_u16_ref(this: *mut Self, __x: *mut vector_u16) {
        let node = __list_imp_vector_u16_allocator_vector_u16::__create_node_vector_u16(
            this as *mut __list_imp_vector_u16_allocator_vector_u16,
            /* prev = */ std::ptr::null_mut::<__list_node_base<vector_u16>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<vector_u16>>(),
            __x,
        );
        let nl = __list_node::<vector_u16>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}
