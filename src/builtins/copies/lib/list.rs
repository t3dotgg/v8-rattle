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

use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
use crate::src::builtins::copies::lib::__memory::allocation_guard::__allocation_guard_c266;
use crate::src::builtins::copies::lib::__memory::allocator::allocator_2192;
use crate::src::builtins::copies::lib::__memory::allocator_traits::allocator_traits_d2f5;
use crate::src::builtins::copies::lib::__memory::construct_at::{__construct_at_6ee3, __destroy_at_8bb8};
use crate::src::builtins::copies::lib::__memory::pointer_traits::{pointer_traits_48ae, pointer_traits_a1e2};
use crate::src::compiler::code_assembler::CodeAssemblerLabel;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base_CodeAssemblerLabel_void_ptr {
    pub __prev_: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
    pub __next_: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
}

impl __list_node_base_CodeAssemblerLabel_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }

    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self { Self { __prev_: __prev, __next_: __next } }

    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self { pointer_traits_48ae::pointer_to(this) }

    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node_CodeAssemblerLabel_void_ptr {
        pointer_traits_a1e2::pointer_to(this as *mut __list_node_CodeAssemblerLabel_void_ptr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_CodeAssemblerLabel_void_ptr {
    pub base: __list_node_base_CodeAssemblerLabel_void_ptr,
    pub __value_: CodeAssemblerLabel,
}

impl __list_node_CodeAssemblerLabel_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut CodeAssemblerLabel { &raw mut (*this).__value_ }

    #[inline]
    pub unsafe fn new(
        __prev: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
        __next: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
    ) -> Self {
        Self {
            base: __list_node_base_CodeAssemblerLabel_void_ptr::new(__prev, __next),
            __value_: rt::room!(CodeAssemblerLabel),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base_CodeAssemblerLabel_void_ptr {
        pointer_traits_48ae::pointer_to(this as *mut __list_node_base_CodeAssemblerLabel_void_ptr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator_CodeAssemblerLabel_void_ptr {
    pub __ptr_: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
}

impl __list_iterator_CodeAssemblerLabel_void_ptr {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base_CodeAssemblerLabel_void_ptr) -> Self { Self { __ptr_: __p } }

    #[inline]
    pub unsafe fn op_deref(self) -> *mut CodeAssemblerLabel {
        __list_node_CodeAssemblerLabel_void_ptr::__get_value(__list_node_base_CodeAssemblerLabel_void_ptr::__as_node(
            self.__ptr_,
        ))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq(
    __x: __list_iterator_CodeAssemblerLabel_void_ptr,
    __y: __list_iterator_CodeAssemblerLabel_void_ptr,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne(
    __x: __list_iterator_CodeAssemblerLabel_void_ptr,
    __y: __list_iterator_CodeAssemblerLabel_void_ptr,
) -> bool {
    !op_eq(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_3857 {
    pub __end_: __list_node_base_CodeAssemblerLabel_void_ptr,
    pub __size_: usize,
}

impl __list_imp_3857 {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base_CodeAssemblerLabel_void_ptr {
        pointer_traits_48ae::pointer_to(&raw const (*this).__end_ as *mut __list_node_base_CodeAssemblerLabel_void_ptr)
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_CodeAssemblerLabel_void_ptr {
        __list_iterator_CodeAssemblerLabel_void_ptr::new((*this).__end_.__next_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_CodeAssemblerLabel_void_ptr {
        __list_iterator_CodeAssemblerLabel_void_ptr::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn __create_node_ArrayBuiltinsAssembler_ptr(
        this: *mut Self,
        __prev: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
        __next: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
        __args: *mut *mut ArrayBuiltinsAssembler,
    ) -> *mut __list_node_CodeAssemblerLabel_void_ptr {
        let mut guard = rt::room!(__allocation_guard_c266);
        __allocation_guard_c266::ctor_89ca(&raw mut guard, *(this as *mut allocator_2192), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_6ee3(__allocation_guard_c266::__get(&raw const guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_d2f5::construct_9542(
            *(this as *mut allocator_2192),
            __list_node_CodeAssemblerLabel_void_ptr::__get_value(__allocation_guard_c266::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_c266::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node_CodeAssemblerLabel_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_d2f5::destroy_CodeAssemblerLabel_0(
            *(this as *mut allocator_2192),
            __list_node_CodeAssemblerLabel_void_ptr::__get_value(__node),
        );
        __destroy_at_8bb8(__node);
        allocator_traits_d2f5::deallocate(this as *mut allocator_2192, __node, 1);
    }

    // Unlink nodes [__f, __l]
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
        __l: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
    ) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base_CodeAssemblerLabel_void_ptr::ctor(&raw mut (*this).__end_);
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
                let np = __list_node_base_CodeAssemblerLabel_void_ptr::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_CodeAssemblerLabel {
    pub base: __list_imp_3857,
}

impl rt::Destroy for list_CodeAssemblerLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut list_CodeAssemblerLabel) { list_CodeAssemblerLabel::dtor(this) }
}

impl list_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __list_imp_3857::dtor(this as *mut __list_imp_3857); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __list_imp_3857::ctor(this as *mut __list_imp_3857); }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator_CodeAssemblerLabel_void_ptr {
        __list_imp_3857::begin(this as *mut __list_imp_3857)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator_CodeAssemblerLabel_void_ptr {
        __list_imp_3857::end(this as *mut __list_imp_3857)
    }

    // Link in nodes [__f, __l] at the back of the list
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
        __l: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
    ) {
        (*__l).__next_ = __list_imp_3857::__end_as_link(this as *const __list_imp_3857);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }

    pub unsafe fn emplace_back_ArrayBuiltinsAssembler_ptr(
        this: *mut Self,
        __args: *mut *mut ArrayBuiltinsAssembler,
    ) -> *mut CodeAssemblerLabel {
        let node = __list_imp_3857::__create_node_ArrayBuiltinsAssembler_ptr(
            this as *mut __list_imp_3857,
            std::ptr::null_mut::<__list_node_base_CodeAssemblerLabel_void_ptr>(),
            std::ptr::null_mut::<__list_node_base_CodeAssemblerLabel_void_ptr>(),
            __args,
        );
        let nl = __list_node_CodeAssemblerLabel_void_ptr::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node_CodeAssemblerLabel_void_ptr::__get_value(node)
    }
}
