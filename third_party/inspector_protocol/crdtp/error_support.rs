// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/error_support.cc, third_party/inspector_protocol/crdtp/error_support.h

use crate::include::v8_maybe::New;
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::third_party::inspector_protocol::crdtp::span::span_from_string;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::{Place as _, Ptr, Text as _};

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
    pub stack: vector<ErrorSupportSegment, allocator<ErrorSupportSegment>>,
    pub errors: string,
}

impl ErrorSupport {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new() -> Self { Self { stack: vector::new(), errors: string::new() } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.errors.destroy();
        self.stack.destroy();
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
    pub name: Ptr<i8>,
}

impl ErrorSupportSegment {
    #[inline(always)]
    pub unsafe fn index(&self) -> Ptr<usize> { Ptr::new(&raw const self.name as *mut usize) }
}

impl ErrorSupportSegment {
    #[inline]
    pub unsafe fn new() -> Self { Self { type_: SegmentType::EMPTY, name: Ptr::null() } }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for ErrorSupport {
    #[inline(always)]
    unsafe fn destroy(this: *mut ErrorSupport) { ErrorSupport::destroy(&*this) }
}

rt::forward!(ErrorSupportSegment as New: new() -> Self = Self::new);

impl ErrorSupport {
    /// Push / Pop operations for the path segments; after Push, either set_name or
    /// set_index must be called exactly once.
    pub unsafe fn push(&self) { self.stack.emplace_back(); }

    pub unsafe fn pop(&self) { self.stack.pop_back(); }

    /// Sets the name of the current segment on the stack; e.g. a field name.
    /// |name| must be a C++ string literal in 7 bit US-ASCII.
    pub unsafe fn set_name(&self, name: Ptr<i8>) {
        self.stack.back_mut().m().type_ = SegmentType::NAME;
        self.stack.back_mut().m().name = name;
    }

    /// Sets the index of the current segment on the stack; e.g. an array index.
    pub unsafe fn set_index(&self, index: usize) {
        self.stack.back_mut().m().type_ = SegmentType::INDEX;
        *self.stack.back_mut().index().m() = index;
    }

    /// Materializes the error internally. |error| must be a C++ string literal
    /// in 7 bit US-ASCII.
    pub unsafe fn add_error(&self, error: Ptr<i8>) {
        if !self.errors.empty() {
            self.errors.add_assign_2(c"; ".p());
        }
        let mut ii: usize = 0;
        while ii < self.stack.size() {
            if ii != 0 {
                self.errors.add_assign_i8(b'.' as i8);
            }
            let s = self.stack.index_mut(ii);
            match s.type_ {
                SegmentType::NAME => {
                    self.errors.add_assign_2(s.name);
                }
                SegmentType::INDEX => {
                    rt::temp!(t, string);
                    self.errors.add_assign({
                        to_string_usize(t.p().raw(), *s.index());
                        t.live()
                    });
                }
                _ => {}
            }
            ii += 1;
        }
        self.errors.add_assign_2(c": ".p());
        self.errors.add_assign_2(error);
    }

    /// Returns the semicolon-separated list of errors as in 7 bit ASCII.
    pub unsafe fn errors(&self) -> span<u8> { span_from_string(self.errors.p()) }
}
