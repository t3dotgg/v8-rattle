// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-array-inl.h, src/objects/js-array.h

use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    DOUBLE_SIZE_LOG2, IterationKind, MAX_REGULAR_HEAP_OBJECT_SIZE, MAX_UINT32, RelaxedLoadTag,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::{FixedArrayBase, MAX_FIXED_ARRAY_CAPACITY};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunctionWithPrototype;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{EnsureElementsMode, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Number;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArray {
    pub base: JSObject,
    pub length: TaggedMember<Number>,
}
const _: () = assert!(JSArray::MAX_ARRAY_LENGTH == MAX_UINT32);
const _: () = assert!(JSArray::MAX_ARRAY_INDEX == MAX_UINT32 - 1);
const _: () = assert!(JSArray::MAX_FAST_ARRAY_LENGTH <= JSArray::MAX_ARRAY_LENGTH);
const _: () = assert!(JSArray::MAX_FAST_ARRAY_LENGTH <= MAX_FIXED_ARRAY_CAPACITY);

impl JSArray {
    /// Number of element slots to pre-allocate for an empty array.
    pub const PREALLOCATED_ARRAY_ELEMENTS: i32 = 4;

    pub const LENGTH_DESCRIPTOR_INDEX: i32 = 0;

    /// Max. number of elements being copied in Array builtins.
    pub const MAX_COPY_ELEMENTS: i32 = 100;

    /// Maximum array length for which Maglev/TurboFan inline an insertion sort
    /// instead of calling the generic PowerSort builtin.  PowerSort itself uses
    /// BinaryInsertionSort below this threshold too.
    pub const MAX_INLINE_SORT_LENGTH: i32 = 16;

    /// Valid array indices range from +0 <= i < 2^32 - 1 (kMaxUInt32).
    pub const MAX_ARRAY_LENGTH: u32 = JSObject::MAX_ELEMENT_COUNT;

    pub const MAX_ARRAY_INDEX: u32 = JSObject::MAX_ELEMENT_INDEX;

    /// This constant is somewhat arbitrary. Any large enough value would work.
    pub const MAX_FAST_ARRAY_LENGTH: u32 = 32 * 1024 * 1024;

    /// Min. stack size for detecting an Array.prototype.join() call cycle.
    pub const MIN_JOIN_STACK_SIZE: u32 = 2;

    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const INITIAL_MAX_FAST_ELEMENT_ARRAY: i32 =
        (MAX_REGULAR_HEAP_OBJECT_SIZE - size_of::<FixedArray>() as i32 - Self::HEADER_SIZE) >> DOUBLE_SIZE_LOG2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayIterator {
    pub base: JSObject,
    pub iterated_object: TaggedMember<JSReceiver>,
    pub next_index: TaggedMember<Number>,
    /// SmiTagged<IterationKind>.
    pub kind: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateLiteralObject {
    pub base: JSArray,
    pub raw: TaggedMember<JSArray>,
    pub function_literal_id: TaggedMember<Smi>,
    pub slot_id: TaggedMember<Smi>,
}

impl TemplateLiteralObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayConstructor {
    pub base: JSFunctionWithPrototype,
}

impl JSArray {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// [length]: The length property.
    #[inline]
    pub unsafe fn length(this: *const Self) -> TaggedUnion<Number, TaggedObject> { (*this).length.load_3() }

    #[inline]
    pub unsafe fn set_length_number(this: *mut Self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        <TaggedMember<Number>>::relaxed_store::<TaggedUnion<Number, TaggedObject>>(
            &raw mut (*this).length,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn length_with_relaxed_load_tag(
        this: *const Self,
        p1: RelaxedLoadTag,
    ) -> TaggedUnion<Number, TaggedObject> {
        <TaggedMember<Number>>::relaxed_load::<TaggedUnion<Number, TaggedObject>>(&raw const (*this).length)
    }

    /// Overload the length setter to skip write barrier when the length
    /// is set to a smi. This matches the set function on FixedArray.
    #[inline]
    pub unsafe fn set_length(this: *mut Self, length: TaggedSmi) {
        Self::set_length_number(
            this,
            TaggedUnion::<Number, TaggedObject>::from_tagged_smi(length),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_length_would_normalize_heap(heap: *mut Heap, new_length: u32) -> bool {
        new_length > Self::MAX_FAST_ARRAY_LENGTH
    }

    /// Set the content of the array to the content of storage.
    #[inline]
    pub unsafe fn set_content(isolate: *mut Isolate, array: DirectHandle<Self>, storage: DirectHandle<FixedArrayBase>) {
        let storage_len =
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(storage.arrow().arrow().arrow()));
        JSObject::ensure_can_contain_elements_fixed_array_base(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<JSObject>, JSObject, Self>(array),
            storage,
            storage_len,
            EnsureElementsMode::ALLOW_COPIED_DOUBLE_ELEMENTS,
        );
        JSObject::set_elements(
            array.arrow().arrow().arrow() as *mut JSObject,
            storage.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_length(array.arrow().arrow().arrow(), Smi::from_uint(storage_len));
    }

    /// Checks whether the Array has the current realm's Array.prototype as its
    /// prototype. This function is best-effort and only gives a conservative
    /// approximation, erring on the side of false, in particular with respect
    /// to Proxies and objects with a hidden prototype.
    #[inline]
    pub unsafe fn has_array_prototype(this: *mut Self, isolate: *mut Isolate) -> bool {
        Map::prototype(HeapObject::map(&raw const (*this).base.base.base).arrow())
            .base
            .base
            .eq(Isolate::initial_array_prototype(isolate).deref().base.base)
    }
}

impl TemplateLiteralObject {
    #[inline]
    pub unsafe fn set_raw(this: *mut Self, value: Tagged<JSArray>, mode: WriteBarrierMode) {
        <TaggedMember<JSArray>>::store(&raw mut (*this).raw, &raw mut (*this).base.base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn function_literal_id(this: *const Self) -> i32 { (*this).function_literal_id.load_smi().value() }

    #[inline]
    pub unsafe fn set_function_literal_id(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).function_literal_id,
            &raw mut (*this).base.base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn slot_id(this: *const Self) -> i32 { (*this).slot_id.load_smi().value() }

    #[inline]
    pub unsafe fn set_slot_id(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).slot_id,
            &raw mut (*this).base.base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSArrayIterator {
    #[inline]
    pub unsafe fn iterated_object(this: *const Self) -> Tagged<JSReceiver> { (*this).iterated_object.load() }

    #[inline]
    pub unsafe fn set_iterated_object(this: *mut Self, value: Tagged<JSReceiver>, mode: WriteBarrierMode) {
        <TaggedMember<JSReceiver>>::store(
            &raw mut (*this).iterated_object,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn next_index(this: *const Self) -> TaggedUnion<Number, TaggedObject> { (*this).next_index.load_3() }

    #[inline]
    pub unsafe fn set_next_index(this: *mut Self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        <TaggedMember<Number>>::store_heap_object_ptr_2(
            &raw mut (*this).next_index,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_kind(this: *const Self) -> i32 { (*this).kind.load_smi().value() }

    #[inline]
    pub unsafe fn set_raw_kind(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).kind,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// [kind]: the [[ArrayIterationKind]] inobject property.
    #[inline]
    pub unsafe fn kind(this: *const Self) -> IterationKind { IterationKind::from_raw(Self::raw_kind(this)) }

    #[inline]
    pub unsafe fn set_kind(this: *mut Self, kind: IterationKind) { Self::set_raw_kind(this, kind as i32); }
}
