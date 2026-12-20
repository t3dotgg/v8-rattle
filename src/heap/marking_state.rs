// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-state-inl.h, src/heap/marking-state.h

use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::marking::MarkBit;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::Tagged_HeapObject;

impl MarkingStateBase_MarkingState_0 {
    pub unsafe fn new(isolate: *const Isolate) -> Self { Self { isolate_: isolate } }
}

impl MarkingStateBase_NonAtomicMarkingState_1 {
    pub unsafe fn new(isolate: *const Isolate) -> Self { Self { isolate_: isolate } }
}

impl MarkingStateBase_MarkingState_0 {
    #[inline(always)]
    pub unsafe fn IsMarked(self, obj: Tagged_HeapObject) -> bool { MarkBit::Get_0(&MarkBit::From(self.isolate_, obj)) }
}

impl MarkingStateBase_NonAtomicMarkingState_1 {
    #[inline(always)]
    pub unsafe fn IsMarked(self, obj: Tagged_HeapObject) -> bool { MarkBit::From(self.isolate_, obj).Get_1() }
}

impl MarkingStateBase_MarkingState_0 {
    #[inline(always)]
    pub unsafe fn IsUnmarked(self, obj: Tagged_HeapObject) -> bool { !self.IsMarked(obj) }
}

impl MarkingStateBase_NonAtomicMarkingState_1 {
    #[inline(always)]
    pub unsafe fn IsUnmarked(self, obj: Tagged_HeapObject) -> bool { !self.IsMarked(obj) }
}

impl MarkingStateBase_MarkingState_0 {
    #[inline(always)]
    pub unsafe fn TryMark(this: *mut Self, obj: Tagged_HeapObject) -> bool {
        MarkBit::Set_0(&mut MarkBit::From((*this).isolate_, obj))
    }

    #[inline(always)]
    pub unsafe fn TryMarkAndAccountLiveBytes(this: *mut Self, obj: Tagged_HeapObject) -> bool {
        if Self::TryMark(this, obj) {
            MutablePage::IncrementLiveBytesAtomically(
                MutablePage::FromHeapObject((*this).isolate_, obj),
                *SafeHeapObjectSize::base_value_a903e(&mut HeapObject::SafeSize(obj.op_arrow())) as isize,
            );
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn TryMarkAndAccountLiveBytes_u32(this: *mut Self, obj: Tagged_HeapObject, object_size: u32) -> bool {
        if Self::TryMark(this, obj) {
            MutablePage::IncrementLiveBytesAtomically(
                MutablePage::FromHeapObject((*this).isolate_, obj),
                object_size as isize,
            );
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingStateBase_MarkingState_0 {
    pub isolate_: *const Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingStateBase_NonAtomicMarkingState_1 {
    pub isolate_: *const Isolate,
}

// This is used by marking visitors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingState {
    pub base: MarkingStateBase_MarkingState_0,
}

impl MarkingState {
    #[inline]
    pub unsafe fn new(isolate: *const Isolate) -> Self { Self { base: MarkingStateBase_MarkingState_0::new(isolate) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicMarkingState {
    pub base: MarkingStateBase_NonAtomicMarkingState_1,
}

impl NonAtomicMarkingState {
    #[inline]
    pub unsafe fn new(isolate: *const Isolate) -> Self {
        Self { base: MarkingStateBase_NonAtomicMarkingState_1::new(isolate) }
    }
}
