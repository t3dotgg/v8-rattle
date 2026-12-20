// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-state-inl.h, src/heap/marking-state.h

use crate::opaque::HeapObjectSizeTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::marking::MarkBit;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::Tagged_HeapObject;

impl<ConcreteState: Copy, const access_mode: i32> MarkingStateBase<ConcreteState, access_mode> {
    pub unsafe fn new(isolate: *const Isolate) -> Self { Self { isolate_: isolate, _of: std::marker::PhantomData } }
}

impl MarkingStateBase<MarkingState, 0> {
    #[inline(always)]
    pub unsafe fn internal_IsMarked_Tagged_HeapObject_const_70ed4(self, obj: Tagged_HeapObject) -> bool {
        MarkBit::Get_0(&MarkBit::From(self.isolate_, obj))
    }

    #[inline(always)]
    pub unsafe fn internal_IsUnmarked_Tagged_HeapObject_const_18954(self, obj: Tagged_HeapObject) -> bool {
        !self.internal_IsMarked_Tagged_HeapObject_const_70ed4(obj)
    }

    #[inline(always)]
    pub unsafe fn TryMark(this: *mut Self, obj: Tagged_HeapObject) -> bool {
        MarkBit::Set_0(&mut MarkBit::From((*this).isolate_, obj))
    }

    #[inline(always)]
    pub unsafe fn TryMarkAndAccountLiveBytes(this: *mut Self, obj: Tagged_HeapObject) -> bool {
        if Self::TryMark(this, obj) {
            MutablePage::IncrementLiveBytesAtomically(
                MutablePage::FromHeapObject((*this).isolate_, obj),
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut HeapObject::SafeSize(obj.op_arrow()))
                    as isize,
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

impl MarkingStateBase<NonAtomicMarkingState, 1> {
    #[inline(always)]
    pub unsafe fn internal_IsMarked_Tagged_HeapObject_const_7a5c7(self, obj: Tagged_HeapObject) -> bool {
        MarkBit::From(self.isolate_, obj).Get_1()
    }

    #[inline(always)]
    pub unsafe fn internal_IsUnmarked_Tagged_HeapObject_const_bd07a(self, obj: Tagged_HeapObject) -> bool {
        !self.internal_IsMarked_Tagged_HeapObject_const_7a5c7(obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingStateBase<ConcreteState, const access_mode: i32> {
    pub isolate_: *const Isolate,
    pub _of: std::marker::PhantomData<ConcreteState>,
}

// This is used by marking visitors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingState {
    pub base: MarkingStateBase<MarkingState, 0>,
}

impl MarkingState {
    #[inline]
    pub unsafe fn new(isolate: *const Isolate) -> Self { Self { base: MarkingStateBase::<Self, 0>::new(isolate) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicMarkingState {
    pub base: MarkingStateBase<NonAtomicMarkingState, 1>,
}

impl NonAtomicMarkingState {
    #[inline]
    pub unsafe fn new(isolate: *const Isolate) -> Self { Self { base: MarkingStateBase::<Self, 1>::new(isolate) } }
}
