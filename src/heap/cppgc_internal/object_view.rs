// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-view.h

use crate::lib::atomic::memory_order_;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_object_header::{EncodedHalf, HeapObjectHeader, LoadEncoded};
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage};
use rt::{Place as _, Ptr, Text as _};

/// ObjectView allows accessing a header within the bounds of the actual object.
/// It is not exposed externally and does not keep the underlying object alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectView<const A0: u8> {
    pub header: Ptr<HeapObjectHeader>,
    pub base_page: Ptr<BasePage>,
    pub is_large_object: bool,
}

impl<const A0: u8> ObjectView<A0> {
    #[inline(always)]
    pub unsafe fn construct(&self, header: Ptr<HeapObjectHeader>)
    where
        HeapObjectHeader: LoadEncoded<A0, { EncodedHalf::Low as u8 }, { memory_order_::RELAXED }>,
    {
        self.m().header = header;
        self.m().base_page = BasePage::from_payload_mut(self.header.cast());
        self.m().is_large_object = self.header.is_large_object::<A0>();
        // DCHECK_EQ(Start() + Size(), End());
    }

    #[inline(always)]
    pub unsafe fn size(&self) -> usize
    where
        HeapObjectHeader: LoadEncoded<A0, { EncodedHalf::Low as u8 }, { memory_order_::RELAXED }>,
    {
        if self.is_large_object {
            LargePage::from(self.base_page).object_size()
        } else {
            self.header.object_size::<A0>()
        }
    }
}

impl ObjectView<{ AccessMode::NonAtomic as u8 }> {
    #[inline(always)]
    pub unsafe fn start(&self) -> Ptr<u8> { self.header.object_start() }
}
