// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/error_support.cc, third_party/inspector_protocol/crdtp/error_support.h

use crate::lib::string::string;
use crate::src::copies::lib::__vector::vector::__Cr_vector_Segment_cdbb0;
use crate::src::copies::lib::span::span_const_u8;
use crate::third_party::inspector_protocol::crdtp::span::SpanFrom_string_ref;
use crate::third_party::libc__::src::src::string::to_string_usize;

impl ErrorSupport {
    pub unsafe fn Push(this: *mut Self) { __Cr_vector_Segment_cdbb0::emplace_back(&raw mut (*this).stack_); }

    pub unsafe fn Pop(this: *mut Self) { __Cr_vector_Segment_cdbb0::pop_back(&raw mut (*this).stack_); }

    pub unsafe fn SetName(this: *mut Self, name: *const i8) {
        (*__Cr_vector_Segment_cdbb0::back(&raw mut (*this).stack_)).type_ = Self::NAME;
        (*__Cr_vector_Segment_cdbb0::back(&raw mut (*this).stack_)).name = name;
    }

    pub unsafe fn SetIndex(this: *mut Self, index: usize) {
        (*__Cr_vector_Segment_cdbb0::back(&raw mut (*this).stack_)).type_ = Self::INDEX;
        *(*__Cr_vector_Segment_cdbb0::back(&raw mut (*this).stack_)).index() = index;
    }

    pub unsafe fn AddError(this: *mut Self, error: *const i8) {
        if !string::empty(&raw const (*this).errors_) {
            string::op_add_assign_i8_ptr(&raw mut (*this).errors_, c"; ".as_ptr());
        }
        let mut ii: usize = 0;
        while ii < __Cr_vector_Segment_cdbb0::size(&raw const (*this).stack_) {
            if ii != 0 {
                string::op_add_assign(&raw mut (*this).errors_, b'.' as i8);
            }
            let s: *const ErrorSupport_Segment = __Cr_vector_Segment_cdbb0::op_index(&raw mut (*this).stack_, ii);
            match (*s).type_ {
                Self::NAME => {
                    string::op_add_assign_i8_ptr(&raw mut (*this).errors_, (*s).name);
                }
                Self::INDEX => {
                    {
                        rt::temp!(t_1, string);
                        to_string_usize(t_1.p(), *(*s).index());
                        string::op_add_assign_string_ref(&raw mut (*this).errors_, t_1.live())
                    };
                }
                _ => {}
            }
            ii = ii.wrapping_add(1);
        }
        string::op_add_assign_i8_ptr(&raw mut (*this).errors_, c": ".as_ptr());
        string::op_add_assign_i8_ptr(&raw mut (*this).errors_, error);
    }

    pub unsafe fn Errors(this: *const Self) -> span_const_u8 { SpanFrom_string_ref(&raw const (*this).errors_) }
}

// This abstraction is used when converting between Values and inspector
// objects, e.g. in lib/ValueConversions_{h,cc}.template. As the processing
// enters and exits a branch, we call Push / Pop. Within the branch,
// we either set the name or an index (in case we're processing the element of a
// list/vector). Only once an error is seen, the path which is now on the
// stack is materialized and prefixes the error message. E.g.,
// "foo.bar.2: some error". After error collection, ::Errors() is used to
// access the message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupport {
    pub stack_: __Cr_vector_Segment_cdbb0,
    pub errors_: string,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for ErrorSupport {
    #[inline(always)]
    unsafe fn destroy(this: *mut ErrorSupport) { ErrorSupport::dtor(this) }
}

impl ErrorSupport {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).stack_ = __Cr_vector_Segment_cdbb0::new();
        string::ctor(&raw mut (*this).errors_);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).errors_);
        __Cr_vector_Segment_cdbb0::dtor(&raw mut (*this).stack_);
    }
}

pub type ErrorSupport_SegmentType = u32;
impl ErrorSupport {
    pub const EMPTY: ErrorSupport_SegmentType = 0;
    pub const NAME: ErrorSupport_SegmentType = 1;
    pub const INDEX: ErrorSupport_SegmentType = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupport_Segment {
    pub type_: ErrorSupport_SegmentType,
    pub name: *const i8,
}

impl ErrorSupport_Segment {
    #[inline(always)]
    pub unsafe fn index(&self) -> *mut usize { (&raw const *self as *mut u8).add(8) as *mut usize }
}

impl ErrorSupport_Segment {
    #[inline]
    pub unsafe fn new() -> Self { Self { type_: ErrorSupport::EMPTY, name: std::ptr::null::<i8>() } }
}
