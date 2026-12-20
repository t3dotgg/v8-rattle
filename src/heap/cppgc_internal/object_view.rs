// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-view.h

use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage};

// ObjectView allows accessing a header within the bounds of the actual object.
// It is not exposed externally and does not keep the underlying object alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectView_1 {
    pub header_: *const HeapObjectHeader,
    pub base_page_: *const BasePage,
    pub is_large_object_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectView_0 {
    pub header_: *const HeapObjectHeader,
    pub base_page_: *const BasePage,
    pub is_large_object_: bool,
}

impl ObjectView_1 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, header: *const HeapObjectHeader) {
        (*this).header_ = header;
        (*this).base_page_ = BasePage::internal_FromPayload_void_ptr_18f29((*this).header_ as *mut rt::c_void);
        (*this).is_large_object_ = HeapObjectHeader::IsLargeObject_1((*this).header_);
    }
}

impl ObjectView_0 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, header: *const HeapObjectHeader) {
        (*this).header_ = header;
        (*this).base_page_ = BasePage::internal_FromPayload_void_ptr_18f29((*this).header_ as *mut rt::c_void);
        (*this).is_large_object_ = HeapObjectHeader::IsLargeObject_0((*this).header_);
    }

    #[inline(always)]
    pub unsafe fn Start(this: *const Self) -> *mut u8 { HeapObjectHeader::ObjectStart((*this).header_) }
}

impl ObjectView_1 {
    #[inline(always)]
    pub unsafe fn Size(this: *const Self) -> usize {
        if (*this).is_large_object_ {
            LargePage::ObjectSize(LargePage::internal_From_BasePage_ptr_61197((*this).base_page_))
        } else {
            HeapObjectHeader::ObjectSize_1((*this).header_)
        }
    }
}

impl ObjectView_0 {
    #[inline(always)]
    pub unsafe fn Size(this: *const Self) -> usize {
        if (*this).is_large_object_ {
            LargePage::ObjectSize(LargePage::internal_From_BasePage_ptr_61197((*this).base_page_))
        } else {
            HeapObjectHeader::ObjectSize_0((*this).header_)
        }
    }
}
