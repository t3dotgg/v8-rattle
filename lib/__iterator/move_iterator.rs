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
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_SourceLocation_ptr {
    pub __current_: *mut SourceLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Payload_ptr {
    pub __current_: *mut Payload,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_string_ptr_ptr {
    pub __current_: *mut *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_string_ptr {
    pub __current_: *mut string,
}

impl move_iterator_SourceLocation_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut SourceLocation) -> Self { Self { __current_: __i } }
}

impl move_iterator_Payload_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut Payload) -> Self { Self { __current_: __i } }
}

impl move_iterator_SourceLocation_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Payload_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_SourceLocation_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut SourceLocation {
        iter_move.call_SourceLocation_ptr_ref((*this).__current_)
    }
}

impl move_iterator_Payload_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut Payload { iter_move.call_Payload_ptr_ref((*this).__current_) }
}
