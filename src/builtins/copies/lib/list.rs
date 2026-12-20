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

use crate::lib::__memory::allocation_guard::__allocation_guard_c266;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits_d2f5;
use crate::lib::__memory::construct_at::{__Cr___construct_at_T_T_T_43_e1d4b, __Cr___destroy_at_T_58_6f259};
use crate::lib::list::{__list_imp_3857, __list_node, __list_node_base, list_CodeAssemblerLabel};
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
use crate::src::compiler::code_assembler::CodeAssemblerLabel;

impl __list_imp_3857 {
    #[inline]
    pub unsafe fn __create_node_ArrayBuiltinsAssembler_ptr(
        this: *mut Self,
        __prev: *mut __list_node_base<CodeAssemblerLabel>,
        __next: *mut __list_node_base<CodeAssemblerLabel>,
        __args: *mut *mut ArrayBuiltinsAssembler,
    ) -> *mut __list_node<CodeAssemblerLabel> {
        rt::local!(guard, __allocation_guard_c266);
        __allocation_guard_c266::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<CodeAssemblerLabel>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<CodeAssemblerLabel>(__allocation_guard_c266::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_d2f5::construct_9542(
            allocator::<__list_node<CodeAssemblerLabel>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<CodeAssemblerLabel>::__get_value(__allocation_guard_c266::__get(guard)),
            *__args,
        );
        __allocation_guard_c266::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_CodeAssemblerLabel_void_ptr_ptr(
        this: *mut Self,
        __node: *mut __list_node<CodeAssemblerLabel>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_d2f5::destroy_CodeAssemblerLabel_0(
            allocator::<__list_node<CodeAssemblerLabel>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<CodeAssemblerLabel>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<CodeAssemblerLabel>(__node);
        allocator_traits_d2f5::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node<CodeAssemblerLabel>>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_71d5d(this: *mut Self) { Self::__Cr_clear_c070c(this); }

    pub unsafe fn __Cr_clear_c070c(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<CodeAssemblerLabel>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_CodeAssemblerLabel_void_ptr_ptr(this, np);
            }
        }
    }
}

impl rt::Destroy for list_CodeAssemblerLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_CodeAssemblerLabel) { list_CodeAssemblerLabel::__Cr_dtor_e2c1e(this) }
}

impl list_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn __Cr_dtor_e2c1e(this: *mut Self) { __list_imp_3857::__Cr_dtor_71d5d(this as *mut __list_imp_3857); }

    pub unsafe fn emplace_back_ArrayBuiltinsAssembler_ptr(
        this: *mut Self,
        __args: *mut *mut ArrayBuiltinsAssembler,
    ) -> *mut CodeAssemblerLabel {
        let node = __list_imp_3857::__create_node_ArrayBuiltinsAssembler_ptr(
            this as *mut __list_imp_3857,
            /* prev = */ std::ptr::null_mut::<__list_node_base<CodeAssemblerLabel>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<CodeAssemblerLabel>>(),
            __args,
        );
        let nl = __list_node::<CodeAssemblerLabel>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node::<CodeAssemblerLabel>::__get_value(node)
    }
}
