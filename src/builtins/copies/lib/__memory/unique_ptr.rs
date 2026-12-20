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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__memory::unique_ptr::__unique_ptr_array_bounds_stateless;
use crate::src::builtins::copies::lib::__hash_table::{
    __bucket_list_deallocator_073a, __hash_node_base_df3f, __hash_node_destructor_1090, __hash_node_e5e0,
};
use crate::src::builtins::copies::lib::__memory::pointer_traits::__to_address_450b;
use crate::src::builtins::copies::lib::__tree::{
    __tree_node___value_type_string_i32_void_ptr, __tree_node_destructor_271a, __tree_node_destructor_82ed,
};
use crate::src::builtins::torque_runtime::{Block, Function, Handler};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabel_Type};
use crate::src::copies::lib::__tree::__tree_node_0dde;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_CodeAssemblerLabel {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Block {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Handler {
    pub _empty: u8,
}

impl default_delete_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut CodeAssemblerLabel) {
        if !__ptr.is_null() {
            CodeAssemblerLabel::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Block {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Block) {
        if !__ptr.is_null() {
            Block::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Handler {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Handler) {
        if !__ptr.is_null() {
            Handler::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_9f69 {
    pub __ptr_: *mut __hash_node_e5e0,
    pub __deleter_: __hash_node_destructor_1090,
}

impl rt::Destroy for unique_ptr_9f69 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9f69) { unique_ptr_9f69::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_fa8e {
    pub __ptr_: *mut __tree_node_0dde,
    pub __deleter_: __tree_node_destructor_271a,
}

impl rt::Destroy for unique_ptr_fa8e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fa8e) { unique_ptr_fa8e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_039c {
    pub __ptr_: *mut __tree_node___value_type_string_i32_void_ptr,
    pub __deleter_: __tree_node_destructor_82ed,
}

impl rt::Destroy for unique_ptr_039c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_039c) { unique_ptr_039c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_CodeAssemblerLabel {
    pub __ptr_: *mut CodeAssemblerLabel,
}

impl rt::Destroy for unique_ptr_CodeAssemblerLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CodeAssemblerLabel) { unique_ptr_CodeAssemblerLabel::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Block {
    pub __ptr_: *mut Block,
}

impl rt::Destroy for unique_ptr_Block {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Block) { unique_ptr_Block::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Handler {
    pub __ptr_: *mut Handler,
}

impl rt::Destroy for unique_ptr_Handler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Handler) { unique_ptr_Handler::dtor(this) }
}

impl unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn new_c5a2(__p: *mut CodeAssemblerLabel) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Block {
    #[inline]
    pub unsafe fn new_default_delete_Block_0(__p: *mut Block) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Handler {
    #[inline]
    pub unsafe fn new_default_delete_Handler_0(__p: *mut Handler) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_9f69 {
    #[inline]
    pub unsafe fn new_ffae(__p: *mut __hash_node_e5e0, __d: __hash_node_destructor_1090) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_fa8e {
    #[inline]
    pub unsafe fn new_676e(__p: *mut __tree_node_0dde, __d: __tree_node_destructor_271a) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_039c {
    #[inline]
    pub unsafe fn new_35ac(
        __p: *mut __tree_node___value_type_string_i32_void_ptr,
        __d: __tree_node_destructor_82ed,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Block {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Handler {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_9f69 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_e5e0>()); }
}

impl unique_ptr_fa8e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_0dde>()); }
}

impl unique_ptr_039c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__tree_node___value_type_string_i32_void_ptr>());
    }
}

impl unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<CodeAssemblerLabel>()); }
}

impl unique_ptr_Block {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Block>()); }
}

impl unique_ptr_Handler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Handler>()); }
}

impl unique_ptr_9f69 {
    #[inline]
    pub unsafe fn op_deref_c6bd(this: *const Self) -> *mut __hash_node_e5e0 { (*this).__ptr_ }
}

impl unique_ptr_fa8e {
    #[inline]
    pub unsafe fn op_deref_97b9(this: *const Self) -> *mut __tree_node_0dde { (*this).__ptr_ }
}

impl unique_ptr_039c {
    #[inline]
    pub unsafe fn op_deref_25a1(this: *const Self) -> *mut __tree_node___value_type_string_i32_void_ptr {
        (*this).__ptr_
    }
}

impl unique_ptr_9f69 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_e5e0 { (*this).__ptr_ }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_e5e0 { (*this).__ptr_ }
}

impl unique_ptr_fa8e {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_0dde { (*this).__ptr_ }
}

impl unique_ptr_039c {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node___value_type_string_i32_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn get(self) -> *mut CodeAssemblerLabel { self.__ptr_ }
}

impl unique_ptr_Block {
    #[inline]
    pub unsafe fn get(self) -> *mut Block { self.__ptr_ }
}

impl unique_ptr_Handler {
    #[inline]
    pub unsafe fn get(self) -> *mut Handler { self.__ptr_ }
}

impl unique_ptr_9f69 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_1090 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_fa8e {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_271a { &raw mut (*this).__deleter_ }
}

impl unique_ptr_039c {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_82ed { &raw mut (*this).__deleter_ }
}

impl unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_CodeAssemblerLabel {
        this as *mut default_delete_CodeAssemblerLabel
    }
}

impl unique_ptr_Block {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Block { this as *mut default_delete_Block }
}

impl unique_ptr_Handler {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Handler { this as *mut default_delete_Handler }
}

impl unique_ptr_9f69 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_e5e0 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_e5e0>();
        t
    }
}

impl unique_ptr_fa8e {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_0dde {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_0dde>();
        t
    }
}

impl unique_ptr_039c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node___value_type_string_i32_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node___value_type_string_i32_void_ptr>();
        t
    }
}

impl unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut CodeAssemblerLabel {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<CodeAssemblerLabel>();
        t
    }
}

impl unique_ptr_Block {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Block {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Block>();
        t
    }
}

impl unique_ptr_Handler {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Handler {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Handler>();
        t
    }
}

impl unique_ptr_9f69 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_e5e0) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_1090::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_fa8e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_0dde) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_271a::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_039c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node___value_type_string_i32_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_82ed::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut CodeAssemblerLabel) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_CodeAssemblerLabel)).call(tmp);
        }
    }
}

impl unique_ptr_Block {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Block) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Block)).call(tmp);
        }
    }
}

impl unique_ptr_Handler {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Handler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Handler)).call(tmp);
        }
    }
}

impl __unique_ptr_array_bounds_stateless {
    #[inline]
    pub unsafe fn __in_bounds_4896(self, p1: *mut *mut __hash_node_base_df3f, p2: usize) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_b670 {
    pub __ptr_: *mut *mut __hash_node_base_df3f,
    pub __deleter_: __bucket_list_deallocator_073a,
}

impl unique_ptr_b670 {
    #[inline]
    pub unsafe fn new_4bb8() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_df3f>(),
            __deleter_: __bucket_list_deallocator_073a::new(),
        }
    }

    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_df3f {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_4896(__to_address_450b((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }

    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_073a { &raw mut (*this).__deleter_ }

    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_073a {
        &raw const (*this).__deleter_
    }

    #[inline]
    pub unsafe fn reset_6a5e(this: *mut Self, __ptr: *mut *mut __hash_node_base_df3f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_073a::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_f535(__args: *mut Function) -> unique_ptr_CodeAssemblerLabel {
    let p_1 = rt::operator_new(size_of::<CodeAssemblerLabel>()) as *mut CodeAssemblerLabel;
    CodeAssemblerLabel::ctor(p_1, __args as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    unique_ptr_CodeAssemblerLabel::new_c5a2(p_1)
}

#[inline]
pub unsafe fn make_unique_Block_5ed7(
    __args: *mut Function,
    __args_2: usize,
    __args_3: CodeAssemblerLabel_Type,
) -> unique_ptr_Block {
    let p_1 = rt::operator_new(size_of::<Block>()) as *mut Block;
    Block::ctor(p_1, __args as *mut CodeAssembler, __args_2, __args_3);
    unique_ptr_Block::new_default_delete_Block_0(p_1)
}

#[inline]
pub unsafe fn make_unique_Handler_Function_ptr_ref_Type_0(
    __args: *mut Function,
    __args_2: CodeAssemblerLabel_Type,
) -> unique_ptr_Handler {
    let p_1 = rt::operator_new(size_of::<Handler>()) as *mut Handler;
    Handler::ctor(p_1, __args as *mut CodeAssembler, __args_2);
    unique_ptr_Handler::new_default_delete_Handler_0(p_1)
}
