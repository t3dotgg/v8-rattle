// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-array-inl.h, src/objects/js-array.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{IterationKind, RelaxedLoadTag, kDoubleSizeLog2, kMaxRegularHeapObjectSize};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_FixedArrayBase, DirectHandle_JSArray};
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::Cast_JSObject_JSArray_DirectHandle;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunctionWithPrototype;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{
    ALLOW_COPIED_DOUBLE_ELEMENTS, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_JSArray, Tagged_JSReceiver, Tagged_Number, Tagged_Smi};
use crate::src::objects::tagged_field::{
    TaggedMember_JSArray, TaggedMember_JSReceiver, TaggedMember_Number, TaggedMember_Smi,
};

impl JSArray {
    #[inline]
    pub unsafe fn length(this: *const Self) -> Tagged_Number { (*this).length_.load() }

    #[inline]
    pub unsafe fn set_length_Tagged_Number(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::Relaxed_Store(&raw mut (*this).length_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn length_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> Tagged_Number {
        TaggedMember_Number::Relaxed_Load(&raw const (*this).length_)
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, length: Tagged_Smi) {
        Self::set_length_Tagged_Number(this, Tagged_Number::new_Smi(length), SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn SetLengthWouldNormalize_Heap_ptr(heap: *mut Heap, new_length: u32) -> bool {
        new_length > Self::kMaxFastArrayLength
    }

    #[inline]
    pub unsafe fn SetContent(isolate: *mut Isolate, array: DirectHandle_JSArray, storage: DirectHandle_FixedArrayBase) {
        let storage_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            storage.op_arrow().op_arrow().op_arrow(),
        ));
        JSObject::EnsureCanContainElements_DirectHandle_FixedArrayBase(
            isolate,
            Cast_JSObject_JSArray_DirectHandle(array, SourceLocation::CurrentIfDebug()),
            storage,
            storage_len,
            ALLOW_COPIED_DOUBLE_ELEMENTS,
        );
        JSObject::set_elements(
            array.op_arrow().op_arrow().op_arrow() as *mut JSObject,
            storage.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_length(array.op_arrow().op_arrow().op_arrow(), Smi::FromUInt(storage_len));
    }

    #[inline]
    pub unsafe fn HasArrayPrototype(this: *mut Self, isolate: *mut Isolate) -> bool {
        Map::prototype(HeapObject::map(&raw const (*this).base.base.base).op_arrow())
            .base
            .base
            .op_eq_1_usize(Isolate::initial_array_prototype(isolate).op_deref().base.base)
    }
}

impl TemplateLiteralObject {
    #[inline]
    pub unsafe fn set_raw(this: *mut Self, value: Tagged_JSArray, mode: WriteBarrierMode) {
        TaggedMember_JSArray::store(&raw mut (*this).raw_, &raw mut (*this).base.base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn function_literal_id(this: *const Self) -> i32 { (*this).function_literal_id_.load().value() }

    #[inline]
    pub unsafe fn set_function_literal_id(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).function_literal_id_,
            &raw mut (*this).base.base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn slot_id(this: *const Self) -> i32 { (*this).slot_id_.load().value() }

    #[inline]
    pub unsafe fn set_slot_id(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).slot_id_,
            &raw mut (*this).base.base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSArrayIterator {
    #[inline]
    pub unsafe fn iterated_object(this: *const Self) -> Tagged_JSReceiver { (*this).iterated_object_.load() }

    #[inline]
    pub unsafe fn set_iterated_object(this: *mut Self, value: Tagged_JSReceiver, mode: WriteBarrierMode) {
        TaggedMember_JSReceiver::store(&raw mut (*this).iterated_object_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn next_index(this: *const Self) -> Tagged_Number { (*this).next_index_.load() }

    #[inline]
    pub unsafe fn set_next_index(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::store(&raw mut (*this).next_index_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn raw_kind(this: *const Self) -> i32 { (*this).kind_.load().value() }

    #[inline]
    pub unsafe fn set_raw_kind(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).kind_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> IterationKind { Self::raw_kind(this) }

    #[inline]
    pub unsafe fn set_kind(this: *mut Self, kind: IterationKind) { Self::set_raw_kind(this, kind); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArray {
    pub base: JSObject,
    pub length_: TaggedMember_Number,
}

impl JSArray {
    // Number of element slots to pre-allocate for an empty array.
    pub const kPreallocatedArrayElements: i32 = 4;

    pub const kLengthDescriptorIndex: i32 = 0;

    // Max. number of elements being copied in Array builtins.
    pub const kMaxCopyElements: i32 = 100;

    // Maximum array length for which Maglev/TurboFan inline an insertion sort
    // instead of calling the generic PowerSort builtin.  PowerSort itself uses
    // BinaryInsertionSort below this threshold too.
    pub const kMaxInlineSortLength: i32 = 16;

    // Valid array indices range from +0 <= i < 2^32 - 1 (kMaxUInt32).
    pub const kMaxArrayLength: u32 = JSObject::kMaxElementCount;

    pub const kMaxArrayIndex: u32 = JSObject::kMaxElementIndex;

    // This constant is somewhat arbitrary. Any large enough value would work.
    pub const kMaxFastArrayLength: u32 = 32 * 1024 * 1024;

    // Min. stack size for detecting an Array.prototype.join() call cycle.
    pub const kMinJoinStackSize: u32 = 2;

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kInitialMaxFastElementArray: i32 =
        (kMaxRegularHeapObjectSize - size_of::<FixedArray>() as i32 - Self::kHeaderSize) >> kDoubleSizeLog2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayIterator {
    pub base: JSObject,
    pub iterated_object_: TaggedMember_JSReceiver,
    pub next_index_: TaggedMember_Number,
    // SmiTagged<IterationKind>.
    pub kind_: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateLiteralObject {
    pub base: JSArray,
    pub raw_: TaggedMember_JSArray,
    pub function_literal_id_: TaggedMember_Smi,
    pub slot_id_: TaggedMember_Smi,
}

impl TemplateLiteralObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayConstructor {
    pub base: JSFunctionWithPrototype,
}
