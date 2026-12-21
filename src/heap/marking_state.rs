// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-state-inl.h, src/heap/marking-state.h

use std::marker::PhantomData;
use crate::src::common::globals::AccessMode;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::marking::MarkBit;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::tagged::TaggedHeapObject;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingStateBase<ConcreteState, const ACCESS_MODE: i32> {
    pub isolate: Ptr<Isolate>,
    pub _of: PhantomData<ConcreteState>,
}

/// This is used by marking visitors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingState {
    pub base: MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }>,
}

rt::derives!(MarkingState, base: MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }>);

impl MarkingState {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { base: MarkingStateBase::new(isolate) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicMarkingState {
    pub base: MarkingStateBase<NonAtomicMarkingState, { AccessMode::NON_ATOMIC as i32 }>,
}

rt::derives!(NonAtomicMarkingState, base: MarkingStateBase<NonAtomicMarkingState, { AccessMode::NON_ATOMIC as i32 }>);

impl NonAtomicMarkingState {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { base: MarkingStateBase::new(isolate) } }
}

impl<ConcreteState: Copy, const ACCESS_MODE: i32> MarkingStateBase<ConcreteState, ACCESS_MODE> {
    // Include the non-inl header before the rest of the headers.

    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { isolate, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn is_marked(self, obj: TaggedHeapObject) -> bool
    where
        MarkBit: Get<ACCESS_MODE>,
    {
        <MarkBit as Get<ACCESS_MODE>>::get(&MarkBit::from(self.isolate, obj))
    }

    #[inline(always)]
    pub unsafe fn is_unmarked(self, obj: TaggedHeapObject) -> bool
    where
        MarkBit: Get<ACCESS_MODE>,
    {
        !self.is_marked(obj)
    }
}

pub trait Get<const MODE: i32>: Sized {
    unsafe fn get(&self) -> bool;
}

impl MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }> {
    #[inline(always)]
    pub unsafe fn try_mark(&self, obj: TaggedHeapObject) -> bool {
        MarkBit::set_atomic(Ptr::to(&mut MarkBit::from(self.isolate, obj)).raw())
    }

    /// Helper method for fully marking an object and accounting its live bytes.
    /// Should be used to mark individual objects in one-off cases.
    #[inline(always)]
    pub unsafe fn try_mark_and_account_live_bytes(&self, obj: TaggedHeapObject) -> bool {
        if self.try_mark(obj) {
            MutablePage::from_heap_object(self.isolate, obj)
                .increment_live_bytes_atomically(*Ptr::to(&mut obj.safe_size()).value_move() as isize);
            return true;
        }
        false
    }

    /// Same, but does not require the object to be initialized.
    #[inline(always)]
    pub unsafe fn try_mark_and_account_live_bytes_with_object_size(
        &self,
        obj: TaggedHeapObject,
        object_size: u32,
    ) -> bool {
        if self.try_mark(obj) {
            MutablePage::from_heap_object(self.isolate, obj).increment_live_bytes_atomically(object_size as isize);
            return true;
        }
        false
    }
}
