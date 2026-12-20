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

use crate::lib::__memory::allocation_guard::__Cr___allocation_guard_ca2b_5ca2b;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits_6e03;
use crate::lib::__memory::construct_at::__Cr___destroy_at_T_58_6f259;
use crate::lib::__optional::optional::optional_Stack_const_Type_ptr;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::list::{__list_const_iterator, __list_imp_Block_allocator_Block, __list_node, __list_node_base, list_Block};
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::__memory::construct_at::__construct_at_b30b;

impl rt::Destroy for __list_imp_Block_allocator_Block {
    #[inline(always)]
    unsafe fn destroy(this: *mut __list_imp_Block_allocator_Block) {
        __list_imp_Block_allocator_Block::__Cr_dtor_5a355(this)
    }
}

impl __list_imp_Block_allocator_Block {
    #[inline]
    pub unsafe fn __create_node_fe6f(
        this: *mut Self,
        __prev: *mut __list_node_base<Block>,
        __next: *mut __list_node_base<Block>,
        __args: *mut *mut ControlFlowGraph,
        __args_4: *mut usize,
        __args_5: *mut optional_Stack_const_Type_ptr,
        __args_6: *mut bool,
    ) -> *mut __list_node<Block> {
        rt::local!(guard, __Cr___allocation_guard_ca2b_5ca2b);
        __Cr___allocation_guard_ca2b_5ca2b::ctor_f23e(
            guard,
            allocator::<__list_node<Block>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_b30b(__Cr___allocation_guard_ca2b_5ca2b::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_6e03::construct_Block_52c5(
            allocator::<__list_node<Block>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<Block>::__get_value(__Cr___allocation_guard_ca2b_5ca2b::__get(guard)),
            *__args,
            *__args_4,
            __args_5,
            __args_6,
        );
        __Cr___allocation_guard_ca2b_5ca2b::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_Block_void_ptr_ptr(this: *mut Self, __node: *mut __list_node<Block>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_6e03::destroy_Block_0_allocator___list_node_Block_void_ptr_ref(
            allocator::<__list_node<Block>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<Block>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<Block>(__node);
        allocator_traits_6e03::__Cr_deallocate_T_T_usize_80f13(
            &raw mut (*this).__end_ as *mut allocator<__list_node<Block>>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_5a355(this: *mut Self) { Self::__Cr_clear_d30d4(this); }

    pub unsafe fn __Cr_clear_d30d4(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l: *mut __list_node_base<Block> = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np: *mut __list_node<Block> = __list_node_base::<Block>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_Block_void_ptr_ptr(this, np);
            }
        }
    }
}

impl rt::Destroy for list_Block {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_Block) { list_Block::__Cr_dtor_95954(this) }
}

impl list_Block {
    #[inline]
    pub unsafe fn __Cr_dtor_95954(this: *mut Self) {
        __list_imp_Block_allocator_Block::__Cr_dtor_5a355(this as *mut __list_imp_Block_allocator_Block);
    }

    #[inline]
    pub unsafe fn __Cr_clear_ec145(this: *mut Self) {
        __list_imp_Block_allocator_Block::__Cr_clear_d30d4(this as *mut __list_imp_Block_allocator_Block);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __c: *mut Self) -> *mut Self {
        Self::__move_assign(this, __c, rt::zeroed!(integral_constant<bool>));
        this
    }

    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr_clear_ec145(this);
        __list_imp_Block_allocator_Block::__move_assign_alloc(
            this as *mut __list_imp_Block_allocator_Block,
            __c as *mut __list_imp_Block_allocator_Block,
        );
        Self::splice(this, __list_const_iterator::<Block>::__Cr_new_T_0113b(Self::end(this)), __c);
    }

    pub unsafe fn emplace_back_e803(
        this: *mut Self,
        __args: *mut *mut ControlFlowGraph,
        __args_2: *mut usize,
        __args_3: *mut optional_Stack_const_Type_ptr,
        __args_4: *mut bool,
    ) -> *mut Block {
        let node: *mut __list_node<Block> = __list_imp_Block_allocator_Block::__create_node_fe6f(
            this as *mut __list_imp_Block_allocator_Block,
            /* prev = */ std::ptr::null_mut::<__list_node_base<Block>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<Block>>(),
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        let nl: *mut __list_node_base<Block> = __list_node::<Block>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node::<Block>::__get_value(node)
    }
}
