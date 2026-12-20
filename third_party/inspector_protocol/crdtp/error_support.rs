// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/error_support.cc, third_party/inspector_protocol/crdtp/error_support.h

use crate::lib::__vector::vector::__Cr_vector_Segment_cdbb0;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::third_party::inspector_protocol::crdtp::span::SpanFrom_string_ref;
use crate::third_party::libc__::src::src::string::to_string_usize;

impl ErrorSupport {
    /// Push / Pop operations for the path segments; after Push, either SetName or
    /// SetIndex must be called exactly once.
    pub unsafe fn Push(this: *mut Self) {
        __Cr_vector_Segment_cdbb0::__Cr_emplace_back_1091_bc641(&raw mut (*this).stack_);
    }

    pub unsafe fn Pop(this: *mut Self) { __Cr_vector_Segment_cdbb0::__Cr_pop_back_a6347(&raw mut (*this).stack_); }

    /// Sets the name of the current segment on the stack; e.g. a field name.
    /// |name| must be a C++ string literal in 7 bit US-ASCII.
    pub unsafe fn SetName(this: *mut Self, name: *const i8) {
        (*__Cr_vector_Segment_cdbb0::back(&raw mut (*this).stack_)).type_ = Self::NAME;
        (*__Cr_vector_Segment_cdbb0::back(&raw mut (*this).stack_)).name = name;
    }

    /// Sets the index of the current segment on the stack; e.g. an array index.
    pub unsafe fn SetIndex(this: *mut Self, index: usize) {
        (*__Cr_vector_Segment_cdbb0::back(&raw mut (*this).stack_)).type_ = Self::INDEX;
        *(*__Cr_vector_Segment_cdbb0::back(&raw mut (*this).stack_)).index() = index;
    }

    /// Materializes the error internally. |error| must be a C++ string literal
    /// in 7 bit US-ASCII.
    pub unsafe fn AddError(this: *mut Self, error: *const i8) {
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).errors_) {
            <basic_string<i8>>::op_add_assign_i8_ptr(&raw mut (*this).errors_, c"; ".as_ptr());
        }
        let mut ii: usize = 0;
        while ii < __Cr_vector_Segment_cdbb0::size(&raw const (*this).stack_) {
            if ii != 0 {
                <basic_string<i8>>::op_add_assign(&raw mut (*this).errors_, b'.' as i8);
            }
            let s = __Cr_vector_Segment_cdbb0::op_index(&raw mut (*this).stack_, ii) as *const ErrorSupport_Segment;
            match (*s).type_ {
                Self::NAME => {
                    <basic_string<i8>>::op_add_assign_i8_ptr(&raw mut (*this).errors_, (*s).name);
                }
                Self::INDEX => {
                    rt::temp!(t_1, basic_string<i8>);
                    to_string_usize(t_1.p(), *(*s).index());
                    <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).errors_, t_1.live());
                }
                _ => {}
            }
            ii = ii.wrapping_add(1);
        }
        <basic_string<i8>>::op_add_assign_i8_ptr(&raw mut (*this).errors_, c": ".as_ptr());
        <basic_string<i8>>::op_add_assign_i8_ptr(&raw mut (*this).errors_, error);
    }

    /// Returns the semicolon-separated list of errors as in 7 bit ASCII.
    pub unsafe fn Errors(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> {
        SpanFrom_string_ref(&raw const (*this).errors_)
    }
}

// =============================================================================
// ErrorSupport - For tracking errors in tree structures.
// =============================================================================

/// This abstraction is used when converting between Values and inspector
/// objects, e.g. in lib/ValueConversions_{h,cc}.template. As the processing
/// enters and exits a branch, we call Push / Pop. Within the branch,
/// we either set the name or an index (in case we're processing the element of a
/// list/vector). Only once an error is seen, the path which is now on the
/// stack is materialized and prefixes the error message. E.g.,
/// "foo.bar.2: some error". After error collection, ::Errors() is used to
/// access the message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupport {
    pub stack_: __Cr_vector_Segment_cdbb0,
    pub errors_: basic_string<i8>,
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
        <basic_string<i8>>::ctor(&raw mut (*this).errors_);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).errors_);
        __Cr_vector_Segment_cdbb0::__Cr_dtor_6810b(&raw mut (*this).stack_);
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
