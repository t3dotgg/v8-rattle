// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/stack

use crate::src::base::small_vector::SmallVector_i32_2;
use crate::test_::unittests::copies::lib::deque::{
    deque_WalkState_Frag, deque_WalkState_Info_ptr, deque_WalkState_Regexp_ptr, deque_WalkState_bool,
    deque_WalkState_i32,
};
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_i32_SmallVector_i32_2 {
    pub c: SmallVector_i32_2,
}

impl rt::Destroy for stack_i32_SmallVector_i32_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack_i32_SmallVector_i32_2) { stack_i32_SmallVector_i32_2::dtor(this) }
}

impl stack_i32_SmallVector_i32_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SmallVector_i32_2::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_WalkState_bool {
    pub c: deque_WalkState_bool,
}

impl stack_WalkState_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_WalkState_bool::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_WalkState_i32 {
    pub c: deque_WalkState_i32,
}

impl stack_WalkState_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_WalkState_i32::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_WalkState_Frag {
    pub c: deque_WalkState_Frag,
}

impl stack_WalkState_Frag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_WalkState_Frag::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_WalkState_Info_ptr {
    pub c: deque_WalkState_Info_ptr,
}

impl stack_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_WalkState_Info_ptr::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_WalkState_Regexp_ptr {
    pub c: deque_WalkState_Regexp_ptr,
}

impl stack_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_WalkState_Regexp_ptr::dtor(&raw mut (*this).c); }
}

impl stack_i32_SmallVector_i32_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).c = rt::zeroed!(SmallVector_i32_2);
        SmallVector_i32_2::ctor(&raw mut (*this).c);
    }
}

impl stack_WalkState_bool {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_WalkState_bool::new() } }
}

impl stack_WalkState_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_WalkState_i32::new() } }
}

impl stack_WalkState_Frag {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_WalkState_Frag::new() } }
}

impl stack_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_WalkState_Info_ptr::new() } }
}

impl stack_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_WalkState_Regexp_ptr::new() } }
}

impl stack_WalkState_bool {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_WalkState_bool::empty(&raw const (*this).c) }
}

impl stack_WalkState_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_WalkState_i32::empty(&raw const (*this).c) }
}

impl stack_WalkState_Frag {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_WalkState_Frag::empty(&raw const (*this).c) }
}

impl stack_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_WalkState_Info_ptr::empty(&raw const (*this).c) }
}

impl stack_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_WalkState_Regexp_ptr::empty(&raw const (*this).c) }
}

impl stack_i32_SmallVector_i32_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { SmallVector_i32_2::size(&raw const (*this).c) }

    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut i32 { SmallVector_i32_2::back(&raw mut (*this).c) }
}

impl stack_WalkState_bool {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut WalkState_bool { deque_WalkState_bool::back(&raw mut (*this).c) }
}

impl stack_WalkState_i32 {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut WalkState_i32 { deque_WalkState_i32::back(&raw mut (*this).c) }
}

impl stack_WalkState_Frag {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut WalkState_Frag { deque_WalkState_Frag::back(&raw mut (*this).c) }
}

impl stack_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut WalkState_Info_ptr { deque_WalkState_Info_ptr::back(&raw mut (*this).c) }
}

impl stack_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut WalkState_Regexp_ptr {
        deque_WalkState_Regexp_ptr::back(&raw mut (*this).c)
    }
}

impl stack_i32_SmallVector_i32_2 {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: i32) { SmallVector_i32_2::push_back(&raw mut (*this).c, __v); }
}

impl stack_WalkState_bool {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut WalkState_bool) {
        deque_WalkState_bool::push_back(&raw mut (*this).c, __v);
    }
}

impl stack_WalkState_i32 {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut WalkState_i32) {
        deque_WalkState_i32::push_back(&raw mut (*this).c, __v);
    }
}

impl stack_WalkState_Frag {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut WalkState_Frag) {
        deque_WalkState_Frag::push_back(&raw mut (*this).c, __v);
    }
}

impl stack_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut WalkState_Info_ptr) {
        deque_WalkState_Info_ptr::push_back(&raw mut (*this).c, __v);
    }
}

impl stack_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut WalkState_Regexp_ptr) {
        deque_WalkState_Regexp_ptr::push_back(&raw mut (*this).c, __v);
    }
}

impl stack_i32_SmallVector_i32_2 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { SmallVector_i32_2::pop_back(&raw mut (*this).c, 1); }
}

impl stack_WalkState_bool {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_WalkState_bool::pop_back(&raw mut (*this).c); }
}

impl stack_WalkState_i32 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_WalkState_i32::pop_back(&raw mut (*this).c); }
}

impl stack_WalkState_Frag {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_WalkState_Frag::pop_back(&raw mut (*this).c); }
}

impl stack_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_WalkState_Info_ptr::pop_back(&raw mut (*this).c); }
}

impl stack_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_WalkState_Regexp_ptr::pop_back(&raw mut (*this).c); }
}
