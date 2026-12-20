// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/error_support.cc, third_party/inspector_protocol/crdtp/error_support.h

use crate::experimental::redline::fast::scope::New;
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::lib::vector::VectorErrorSupportSegment;
use crate::third_party::inspector_protocol::crdtp::span::span_from_string;
use crate::third_party::libc__::src::src::string::to_string_usize;

// =============================================================================
// ErrorSupport - For tracking errors in tree structures.
// =============================================================================

/// This abstraction is used when converting between Values and inspector
/// objects, e.g. in lib/ValueConversions_{h,cc}.template. As the processing
/// enters and exits a branch, we call Push / Pop. Within the branch,
/// we either set the name or an index (in case we're processing the element of a
/// list/vector). Only once an error is seen, the path which is now on the
/// stack is materialized and prefixes the error message. E.g.,
/// "foo.bar.2: some error". After error collection, ::errors() is used to
/// access the message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupport {
    pub stack: VectorErrorSupportSegment,
    pub errors: basic_string<i8>,
}

impl ErrorSupport {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).stack = VectorErrorSupportSegment::new();
        <basic_string<i8>>::construct(&raw mut (*this).errors);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).errors);
        VectorErrorSupportSegment::destroy(&raw mut (*this).stack);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SegmentType {
    EMPTY,
    NAME,
    INDEX,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupportSegment {
    pub type_: SegmentType,
    pub name: *const i8,
}

impl ErrorSupportSegment {
    #[inline(always)]
    pub unsafe fn index(&self) -> *mut usize { &raw const self.name as *mut usize }
}

impl ErrorSupportSegment {
    #[inline]
    pub unsafe fn new() -> Self { Self { type_: SegmentType::EMPTY, name: std::ptr::null::<i8>() } }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for ErrorSupport {
    #[inline(always)]
    unsafe fn destroy(this: *mut ErrorSupport) { ErrorSupport::destroy(this) }
}

impl New for ErrorSupportSegment {
    #[inline(always)]
    unsafe fn new() -> Self { ErrorSupportSegment::new() }
}

impl ErrorSupport {
    /// Push / Pop operations for the path segments; after Push, either set_name or
    /// set_index must be called exactly once.
    pub unsafe fn push(this: *mut Self) { VectorErrorSupportSegment::emplace_back_3(&raw mut (*this).stack); }

    pub unsafe fn pop(this: *mut Self) { VectorErrorSupportSegment::pop_back(&raw mut (*this).stack); }

    /// Sets the name of the current segment on the stack; e.g. a field name.
    /// |name| must be a C++ string literal in 7 bit US-ASCII.
    pub unsafe fn set_name(this: *mut Self, name: *const i8) {
        (*VectorErrorSupportSegment::back(&raw mut (*this).stack)).type_ = SegmentType::NAME;
        (*VectorErrorSupportSegment::back(&raw mut (*this).stack)).name = name;
    }

    /// Sets the index of the current segment on the stack; e.g. an array index.
    pub unsafe fn set_index(this: *mut Self, index: usize) {
        (*VectorErrorSupportSegment::back(&raw mut (*this).stack)).type_ = SegmentType::INDEX;
        *(*VectorErrorSupportSegment::back(&raw mut (*this).stack)).index() = index;
    }

    /// Materializes the error internally. |error| must be a C++ string literal
    /// in 7 bit US-ASCII.
    pub unsafe fn add_error(this: *mut Self, error: *const i8) {
        if !<basic_string<i8>>::empty(&raw const (*this).errors) {
            <basic_string<i8>>::add_assign_2(&raw mut (*this).errors, c"; ".as_ptr());
        }
        let mut ii: usize = 0;
        while ii < VectorErrorSupportSegment::size(&raw const (*this).stack) {
            if ii != 0 {
                <basic_string<i8>>::add_assign_i8(&raw mut (*this).errors, b'.' as i8);
            }
            let s = VectorErrorSupportSegment::index(&raw mut (*this).stack, ii) as *const ErrorSupportSegment;
            match (*s).type_ {
                SegmentType::NAME => {
                    <basic_string<i8>>::add_assign_2(&raw mut (*this).errors, (*s).name);
                }
                SegmentType::INDEX => {
                    rt::temp!(t, basic_string<i8>);
                    to_string_usize(t.p(), *(*s).index());
                    <basic_string<i8>>::add_assign(&raw mut (*this).errors, t.live());
                }
                _ => {}
            }
            ii += 1;
        }
        <basic_string<i8>>::add_assign_2(&raw mut (*this).errors, c": ".as_ptr());
        <basic_string<i8>>::add_assign_2(&raw mut (*this).errors, error);
    }

    /// Returns the semicolon-separated list of errors as in 7 bit ASCII.
    pub unsafe fn errors(this: *const Self) -> span<u8, *const u8> { span_from_string(&raw const (*this).errors) }
}
