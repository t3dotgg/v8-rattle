// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-state-inl.h, src/heap/marking-state.h

use std::marker::PhantomData;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::AccessMode;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::marking::MarkBit;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingStateBase<ConcreteState, const ACCESS_MODE: i32> {
    pub isolate: *const Isolate,
    pub _of: PhantomData<ConcreteState>,
}

/// This is used by marking visitors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingState {
    pub base: MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }>,
}

impl MarkingState {
    #[inline]
    pub unsafe fn new(isolate: *const Isolate) -> Self { Self { base: MarkingStateBase::new(isolate) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicMarkingState {
    pub base: MarkingStateBase<NonAtomicMarkingState, { AccessMode::NON_ATOMIC as i32 }>,
}

impl NonAtomicMarkingState {
    #[inline]
    pub unsafe fn new(isolate: *const Isolate) -> Self { Self { base: MarkingStateBase::new(isolate) } }
}

impl<ConcreteState: Copy, const ACCESS_MODE: i32> MarkingStateBase<ConcreteState, ACCESS_MODE> {
    // Include the non-inl header before the rest of the headers.

    pub unsafe fn new(isolate: *const Isolate) -> Self { Self { isolate, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn is_unmarked(self, obj: TaggedHeapObject) -> bool
    where
        Self: IsMarked,
    {
        !<Self as IsMarked>::is_marked(self, obj)
    }
}

impl MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }> {
    #[inline(always)]
    pub unsafe fn is_marked(self, obj: TaggedHeapObject) -> bool {
        MarkBit::get_atomic(&MarkBit::from(self.isolate, obj))
    }

    #[inline(always)]
    pub unsafe fn try_mark(this: *mut Self, obj: TaggedHeapObject) -> bool {
        MarkBit::set_atomic(&mut MarkBit::from((*this).isolate, obj))
    }

    /// Helper method for fully marking an object and accounting its live bytes.
    /// Should be used to mark individual objects in one-off cases.
    #[inline(always)]
    pub unsafe fn try_mark_and_account_live_bytes(this: *mut Self, obj: TaggedHeapObject) -> bool {
        if Self::try_mark(this, obj) {
            MutablePage::increment_live_bytes_atomically(
                MutablePage::from_heap_object((*this).isolate, obj),
                *SafeHeapObjectSize::value_move(&mut HeapObject::safe_size(obj.arrow())) as isize,
            );
            return true;
        }
        false
    }

    /// Same, but does not require the object to be initialized.
    #[inline(always)]
    pub unsafe fn try_mark_and_account_live_bytes_with_object_size(
        this: *mut Self,
        obj: TaggedHeapObject,
        object_size: u32,
    ) -> bool {
        if Self::try_mark(this, obj) {
            MutablePage::increment_live_bytes_atomically(
                MutablePage::from_heap_object((*this).isolate, obj),
                object_size as isize,
            );
            return true;
        }
        false
    }
}

impl MarkingStateBase<NonAtomicMarkingState, { AccessMode::NON_ATOMIC as i32 }> {
    #[inline(always)]
    pub unsafe fn is_marked(self, obj: TaggedHeapObject) -> bool { MarkBit::from(self.isolate, obj).get() }
}

rt::forward!(MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }> as IsMarked: is_marked(this: Self, obj: TaggedHeapObject) -> bool = Self::is_marked);
rt::forward!(MarkingStateBase<NonAtomicMarkingState, { AccessMode::NON_ATOMIC as i32 }> as IsMarked: is_marked(this: Self, obj: TaggedHeapObject) -> bool = Self::is_marked);

pub trait IsMarked: Sized {
    unsafe fn is_marked(this: Self, obj: TaggedHeapObject) -> bool;
}
