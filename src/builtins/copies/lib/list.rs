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

use crate::lib::list::{__list_imp, __list_node, __list_node_base, list};
use crate::lib::memory::{AllocationGuardCodeAssemblerLabel, __construct_at_ptr_ptr, allocator, allocator_traits};
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
use crate::src::compiler::code_assembler::CodeAssemblerLabel;

impl __list_imp<CodeAssemblerLabel, allocator<CodeAssemblerLabel>> {
    #[inline]
    pub unsafe fn __create_node_code_assembler_label(
        this: *mut Self,
        __prev: *mut __list_node_base<CodeAssemblerLabel>,
        __next: *mut __list_node_base<CodeAssemblerLabel>,
        __args: *mut *mut ArrayBuiltinsAssembler,
    ) -> *mut __list_node<CodeAssemblerLabel> {
        rt::object!(
            guard = AllocationGuardCodeAssemblerLabel::construct_allocator(
                allocator::<__list_node<CodeAssemblerLabel>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr::<
            __list_node<CodeAssemblerLabel>,
            *mut __list_node_base<CodeAssemblerLabel>,
            *mut __list_node_base<CodeAssemblerLabel>,
        >(AllocationGuardCodeAssemblerLabel::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<CodeAssemblerLabel>>>::construct_code_assembler_label(
            allocator::<__list_node<CodeAssemblerLabel>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<CodeAssemblerLabel>::__get_value(AllocationGuardCodeAssemblerLabel::__get(guard)),
            *__args,
        );
        AllocationGuardCodeAssemblerLabel::__release_ptr(guard)
    }
}

impl rt::Destroy for list<CodeAssemblerLabel, allocator<CodeAssemblerLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>) {
        list::<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>::destroy_2(this)
    }
}

impl list<CodeAssemblerLabel, allocator<CodeAssemblerLabel>> {
    pub unsafe fn emplace_back_array_builtins_assembler(
        this: *mut Self,
        __args: *mut *mut ArrayBuiltinsAssembler,
    ) -> *mut CodeAssemblerLabel {
        let node = __list_imp::<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>::__create_node_code_assembler_label(
            this as *mut __list_imp<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<CodeAssemblerLabel>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<CodeAssemblerLabel>>(),
            __args,
        );
        let nl = __list_node::<CodeAssemblerLabel>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        __list_node::<CodeAssemblerLabel>::__get_value(node)
    }
}
