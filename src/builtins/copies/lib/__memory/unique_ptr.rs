// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_ptr.h

use crate::lib::__hash_table::{__hash_node, __hash_node_destructor};
use crate::lib::__memory::allocator::allocator_9bfc;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_Block_484a5, unique_ptr_039c, unique_ptr_9f69,
    unique_ptr_CodeAssemblerLabel, unique_ptr_Handler, unique_ptr_fa8e,
};
use crate::lib::__utility::pair::pair_const_string_757d;
use crate::opaque::__hash_value_type_string_67a5;
use crate::src::builtins::torque_runtime::{Block, Handler};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabel_Type};

impl __Cr_default_delete_b7b17<CodeAssemblerLabel> {
    #[inline]
    pub unsafe fn call_CodeAssemblerLabel_ptr(self, __ptr: *mut CodeAssemblerLabel) {
        if !__ptr.is_null() {
            CodeAssemblerLabel::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Block> {
    #[inline]
    pub unsafe fn __Cr_call_Block_ptr_const_a9af7(self, __ptr: *mut Block) {
        if !__ptr.is_null() {
            Block::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Handler> {
    #[inline]
    pub unsafe fn call_Handler_ptr(self, __ptr: *mut Handler) {
        if !__ptr.is_null() {
            Handler::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl rt::Destroy for unique_ptr_9f69 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9f69) { unique_ptr_9f69::__Cr_dtor_7fd8c(this) }
}

impl rt::Destroy for unique_ptr_fa8e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fa8e) { unique_ptr_fa8e::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_039c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_039c) { unique_ptr_039c::__Cr_dtor_c1fd1(this) }
}

impl rt::Destroy for unique_ptr_CodeAssemblerLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CodeAssemblerLabel) { unique_ptr_CodeAssemblerLabel::__Cr_dtor_3acb7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_Block_484a5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Block_484a5) { __Cr_unique_ptr_Block_484a5::__Cr_dtor_5e715(this) }
}

impl rt::Destroy for unique_ptr_Handler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Handler) { unique_ptr_Handler::__Cr_dtor_1d994(this) }
}

impl unique_ptr_9f69 {
    #[inline]
    pub unsafe fn __Cr_dtor_7fd8c(this: *mut Self) {
        Self::reset___hash_node_e5e0_ptr(
            this,
            std::ptr::null_mut::<__hash_node<__hash_value_type_string_67a5, pair_const_string_757d>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___hash_node_e5e0_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_string_67a5, pair_const_string_757d>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator_9bfc>::call___hash_node_e5e0_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn __Cr_dtor_3acb7(this: *mut Self) {
        Self::reset_CodeAssemblerLabel_ptr(this, std::ptr::null_mut::<CodeAssemblerLabel>());
    }

    #[inline]
    pub unsafe fn reset_CodeAssemblerLabel_ptr(this: *mut Self, __p: *mut CodeAssemblerLabel) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CodeAssemblerLabel> { _empty: 0, _of: std::marker::PhantomData }
                .call_CodeAssemblerLabel_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Block_484a5 {
    #[inline]
    pub unsafe fn __Cr_dtor_5e715(this: *mut Self) {
        Self::__Cr_reset_Block_ptr_813c8(this, std::ptr::null_mut::<Block>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Block_ptr_813c8(this: *mut Self, __p: *mut Block) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Block> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Block_ptr_const_a9af7(tmp);
        }
    }
}

impl unique_ptr_Handler {
    #[inline]
    pub unsafe fn __Cr_dtor_1d994(this: *mut Self) { Self::reset_Handler_ptr(this, std::ptr::null_mut::<Handler>()); }

    #[inline]
    pub unsafe fn reset_Handler_ptr(this: *mut Self, __p: *mut Handler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Handler> { _empty: 0, _of: std::marker::PhantomData }.call_Handler_ptr(tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_CodeAssemblerLabel_0(
    assembler: *mut CodeAssembler,
    type_: CodeAssemblerLabel_Type,
) -> unique_ptr_CodeAssemblerLabel {
    let p_1 = rt::operator_new(size_of::<CodeAssemblerLabel>()) as *mut CodeAssemblerLabel;
    CodeAssemblerLabel::ctor(p_1, assembler, type_);
    unique_ptr_CodeAssemblerLabel::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Block_0(
    p1: *mut CodeAssembler,
    p2: usize,
    p3: CodeAssemblerLabel_Type,
) -> __Cr_unique_ptr_Block_484a5 {
    let p_1 = rt::operator_new(size_of::<Block>()) as *mut Block;
    Block::ctor(p_1, p1, p2, p3);
    __Cr_unique_ptr_Block_484a5::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Handler_0(p1: *mut CodeAssembler, p2: CodeAssemblerLabel_Type) -> unique_ptr_Handler {
    let p_1 = rt::operator_new(size_of::<Handler>()) as *mut Handler;
    Handler::ctor(p_1, p1, p2);
    unique_ptr_Handler::new_165(p_1)
}
