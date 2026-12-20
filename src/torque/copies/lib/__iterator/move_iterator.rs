// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/move_iterator.h

use crate::lib::__iterator::iter_move::iter_move;
use crate::lib::__iterator::move_iterator::{move_iterator_string_ptr, move_iterator_string_ptr_ptr};
use crate::lib::string::string;
use crate::src::torque::ast::Identifier;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::types::Type;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_JsonObject_ptr_ptr {
    pub __current_: *mut *const JsonObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Type_ptr_ptr {
    pub __current_: *mut *const Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Block_ptr_ptr_ptr {
    pub __current_: *mut *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Identifier_ptr_ptr {
    pub __current_: *mut *mut Identifier,
}

impl move_iterator_JsonObject_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *const JsonObject) -> Self { Self { __current_: __i } }
}

impl move_iterator_Type_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *const Type) -> Self { Self { __current_: __i } }
}

impl move_iterator_string_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_ptr_826ea(__i: *mut *mut string) -> Self { Self { __current_: __i } }
}

impl move_iterator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_c438f(__i: *mut string) -> Self { Self { __current_: __i } }
}

impl move_iterator_Block_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut *mut Block) -> Self { Self { __current_: __i } }
}

impl move_iterator_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut Identifier) -> Self { Self { __current_: __i } }
}

impl move_iterator_JsonObject_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_string_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_op_inc_b06c9(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_inc_495b4(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Block_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_JsonObject_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *const JsonObject { &raw const (*this).__current_ }
}

impl move_iterator_Type_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *const Type { &raw const (*this).__current_ }
}

impl move_iterator_string_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_base_const_51381(this: *const Self) -> *const *mut *mut string { &raw const (*this).__current_ }
}

impl move_iterator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_base_const_6a74c(this: *const Self) -> *const *mut string { &raw const (*this).__current_ }
}

impl move_iterator_Block_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut *mut Block { &raw const (*this).__current_ }
}

impl move_iterator_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut Identifier { &raw const (*this).__current_ }
}

impl move_iterator_JsonObject_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *const JsonObject {
        iter_move.call_JsonObject_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *const Type {
        iter_move.call_Type_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_string_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_ec6b3(this: *const Self) -> *mut *mut string {
        iter_move.__iter_move_call_string_ptr_ptr_ref_string_ptr_ptr_ref_const_73_a2c75((*this).__current_)
    }
}

impl move_iterator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_8297e(this: *const Self) -> *mut string {
        iter_move.__iter_move_call_string_ptr_ref_string_ptr_ref_const_73_c3e9d((*this).__current_)
    }
}

impl move_iterator_Block_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut *mut Block {
        iter_move.call_Block_ptr_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut Identifier {
        iter_move.call_Identifier_ptr_ptr_ref((*this).__current_)
    }
}

#[inline]
pub unsafe fn op_sub_28c6(
    __x: *const move_iterator_JsonObject_ptr_ptr,
    __y: *const move_iterator_JsonObject_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_JsonObject_ptr_ptr::base(__x), *move_iterator_JsonObject_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_Type_ptr_ptr_Type_ptr_ptr(
    __x: *const move_iterator_Type_ptr_ptr,
    __y: *const move_iterator_Type_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Type_ptr_ptr::base(__x), *move_iterator_Type_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_string_ptr_ptr_string_ptr_ptr(
    __x: *const move_iterator_string_ptr_ptr,
    __y: *const move_iterator_string_ptr_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_string_ptr_ptr::__Cr_base_const_51381(__x),
        *move_iterator_string_ptr_ptr::__Cr_base_const_51381(__y),
    )
}

#[inline]
pub unsafe fn op_sub_string_ptr_string_ptr(
    __x: *const move_iterator_string_ptr,
    __y: *const move_iterator_string_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_string_ptr::__Cr_base_const_6a74c(__x),
        *move_iterator_string_ptr::__Cr_base_const_6a74c(__y),
    )
}

#[inline]
pub unsafe fn op_sub_6151(
    __x: *const move_iterator_Block_ptr_ptr_ptr,
    __y: *const move_iterator_Block_ptr_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Block_ptr_ptr_ptr::base(__x), *move_iterator_Block_ptr_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_5499(
    __x: *const move_iterator_Identifier_ptr_ptr,
    __y: *const move_iterator_Identifier_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Identifier_ptr_ptr::base(__x), *move_iterator_Identifier_ptr_ptr::base(__y))
}
