// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-view.h

use crate::lib::atomic::memory_order_;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_object_header::{EncodedHalf, HeapObjectHeader, LoadEncoded};
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage};

/// ObjectView allows accessing a header within the bounds of the actual object.
/// It is not exposed externally and does not keep the underlying object alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectView<const A0: u8> {
    pub header: *const HeapObjectHeader,
    pub base_page: *const BasePage,
    pub is_large_object: bool,
}

impl<const A0: u8> ObjectView<A0> {
    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, header: *const HeapObjectHeader)
    where
        HeapObjectHeader: LoadEncoded<A0, { EncodedHalf::Low as u8 }, { memory_order_::RELAXED }>,
    {
        (*this).header = header;
        (*this).base_page = BasePage::from_payload_mut((*this).header as *mut rt::c_void);
        (*this).is_large_object = HeapObjectHeader::is_large_object::<A0>((*this).header);
        // DCHECK_EQ(start() + Size(), End());
    }

    #[inline(always)]
    pub unsafe fn size(this: *const Self) -> usize
    where
        HeapObjectHeader: LoadEncoded<A0, { EncodedHalf::Low as u8 }, { memory_order_::RELAXED }>,
    {
        if (*this).is_large_object {
            LargePage::object_size(LargePage::from((*this).base_page))
        } else {
            HeapObjectHeader::object_size::<A0>((*this).header)
        }
    }
}

impl ObjectView<{ AccessMode::NonAtomic as u8 }> {
    #[inline(always)]
    pub unsafe fn start(this: *const Self) -> *mut u8 { HeapObjectHeader::object_start((*this).header) }
}
