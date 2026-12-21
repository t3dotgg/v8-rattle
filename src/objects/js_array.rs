// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-array-inl.h, src/objects/js-array.h

use crate::src::common::globals::{
    DOUBLE_SIZE_LOG2, IterationKind, MAX_REGULAR_HEAP_OBJECT_SIZE, MAX_UINT32, RelaxedLoadTag,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::{FixedArrayBase, MAX_FIXED_ARRAY_CAPACITY};
use crate::src::objects::js_function::JSFunctionWithPrototype;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::{EnsureElementsMode, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Number;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArray {
    pub base: JSObject,
    pub length: TaggedMember<Number>,
}

rt::derives!(JSArray, base: JSObject);
const _: () = assert!(JSArray::MAX_ARRAY_LENGTH == MAX_UINT32);
const _: () = assert!(JSArray::MAX_ARRAY_INDEX == MAX_UINT32 - 1);
const _: () = assert!(JSArray::MAX_FAST_ARRAY_LENGTH <= JSArray::MAX_ARRAY_LENGTH);
const _: () = assert!(JSArray::MAX_FAST_ARRAY_LENGTH <= MAX_FIXED_ARRAY_CAPACITY);

impl JSArray {
    pub unsafe fn array_join_concat_to_sequential_string_plain(
        p0: *mut Isolate,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> usize {
        Self::array_join_concat_to_sequential_string(Ptr::new(p0), p1, p2, p3, p4)
    }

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

rt::derives!(JSArrayIterator, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateLiteralObject {
    pub base: JSArray,
    pub raw: TaggedMember<JSArray>,
    pub function_literal_id: TaggedMember<Smi>,
    pub slot_id: TaggedMember<Smi>,
}

rt::derives!(TemplateLiteralObject, base: JSArray);

impl TemplateLiteralObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayConstructor {
    pub base: JSFunctionWithPrototype,
}

rt::derives!(JSArrayConstructor, base: JSFunctionWithPrototype);

impl JSArray {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// [length]: The length property.
    #[inline]
    pub unsafe fn length(&self) -> TaggedUnion<Number, TaggedObject> { self.length.load_3() }

    #[inline]
    pub unsafe fn set_length_number(&self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        self.length.relaxed_store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn length_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> TaggedUnion<Number, TaggedObject> {
        self.length.relaxed_load::<TaggedUnion<Number, TaggedObject>>()
    }

    /// Overload the length setter to skip write barrier when the length
    /// is set to a smi. This matches the set function on FixedArray.
    #[inline]
    pub unsafe fn set_length(&self, length: TaggedSmi) {
        self.set_length_number(TaggedUnion::from_tagged_smi(length), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn set_length_would_normalize_heap(heap: Ptr<Heap>, new_length: u32) -> bool {
        new_length > Self::MAX_FAST_ARRAY_LENGTH
    }

    /// Set the content of the array to the content of storage.
    #[inline]
    pub unsafe fn set_content(isolate: Ptr<Isolate>, array: DirectHandle<Self>, storage: DirectHandle<FixedArrayBase>) {
        let storage_len = *Ptr::to(&mut storage.ulength()).value_move();
        JSObject::ensure_can_contain_elements_fixed_array_base(
            isolate,
            cast::<JSObject, Self, _, _>(array),
            storage,
            storage_len,
            EnsureElementsMode::ALLOW_COPIED_DOUBLE_ELEMENTS,
        );
        array.set_elements(storage.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        array.set_length(Smi::from_uint(storage_len));
    }

    /// Checks whether the Array has the current realm's Array.prototype as its
    /// prototype. This function is best-effort and only gives a conservative
    /// approximation, erring on the side of false, in particular with respect
    /// to Proxies and objects with a hidden prototype.
    #[inline]
    pub unsafe fn has_array_prototype(&self, isolate: Ptr<Isolate>) -> bool {
        self.map().prototype().base.base.eq(isolate.initial_array_prototype().deref().base.base)
    }
}

impl TemplateLiteralObject {
    #[inline]
    pub unsafe fn set_raw(&self, value: Tagged<JSArray>, mode: WriteBarrierMode) {
        self.raw.store(self.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn function_literal_id(&self) -> i32 { self.function_literal_id.load_smi().value() }

    #[inline]
    pub unsafe fn set_function_literal_id(&self, value: i32) {
        self.function_literal_id.store_smi(
            self.base.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn slot_id(&self) -> i32 { self.slot_id.load_smi().value() }

    #[inline]
    pub unsafe fn set_slot_id(&self, value: i32) {
        self.slot_id.store_smi(
            self.base.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSArrayIterator {
    #[inline]
    pub unsafe fn iterated_object(&self) -> Tagged<JSReceiver> { self.iterated_object.load() }

    #[inline]
    pub unsafe fn set_iterated_object(&self, value: Tagged<JSReceiver>, mode: WriteBarrierMode) {
        self.iterated_object.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn next_index(&self) -> TaggedUnion<Number, TaggedObject> { self.next_index.load_3() }

    #[inline]
    pub unsafe fn set_next_index(&self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        self.next_index.store_heap_object_ptr_2(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn raw_kind(&self) -> i32 { self.kind.load_smi().value() }

    #[inline]
    pub unsafe fn set_raw_kind(&self, value: i32) {
        self.kind.store_smi(self.base.base.base.p(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// [kind]: the [[ArrayIterationKind]] inobject property.
    #[inline]
    pub unsafe fn kind(&self) -> IterationKind { IterationKind::from_raw(self.raw_kind()) }

    #[inline]
    pub unsafe fn set_kind(&self, kind: IterationKind) { self.set_raw_kind(kind as i32); }
}
