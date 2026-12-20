// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::include::v8_internal::{kHeapObjectTag, kWeakHeapObjectTag};
use crate::src::objects::tagged::{
    Tagged_1f9b, Tagged_8d14, Tagged_ByteArray, Tagged_ClearedWeakValue, Tagged_DebugInfo, Tagged_FeedbackMetadata,
    Tagged_FeedbackVector, Tagged_FixedArray, Tagged_HeapNumber, Tagged_HeapObject, Tagged_HeapObjectReference,
    Tagged_JSCallable, Tagged_JSFunction, Tagged_JSObject, Tagged_JSReceiver, Tagged_Map, Tagged_MaybeObject,
    Tagged_Object, Tagged_OrderedHashMap, Tagged_OrderedHashSet, Tagged_OrderedNameDictionary,
    Tagged_ReadOnly_ByteArray, Tagged_ReadOnly_FixedArray, Tagged_ReadOnly_InternalizedString,
    Tagged_ReadOnly_OrderedHashMap, Tagged_ReadOnly_OrderedHashSet, Tagged_ReadOnly_PropertyArray, Tagged_Script,
    Tagged_Smi, Tagged_String_, Tagged_TrustedFixedArray, Tagged_Union_Smi_TrustedObject, Tagged_Weak_HeapObject,
    Tagged_af7b,
};
use crate::src::objects::tagged_impl::TaggedImpl_0_usize;
use crate::test_::common::copies::src::objects::tagged::Tagged_ReadOnly_OrderedNameDictionary;
use crate::test_::unittests::copies::src::objects::managed::{Managed_WithSharedManagedTag, TrustedManaged_DeleteCounter};

impl Tagged_Weak_HeapObject {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_ClearedWeakValue(other: Tagged_ClearedWeakValue) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_ByteArray(other: Tagged_Weak_ByteArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_FixedArray(other: Tagged_Weak_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

// Generic Tagged<T> for Unions. This doesn't allow direct access to the object,
// aside from casting.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_FixedArray_ByteArray {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_FixedArray_Weak_ByteArray {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_FixedArray_Weak_FixedArray {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_60d8 {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_5b2e {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_JSPrimitive {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_Map_Weak_Map {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_Map {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_ReadOnly_FixedArray {
    pub base: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Smi_Weak_FixedArray {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Union_Weak_FixedArray_ByteArray {
    pub base: TaggedImpl_0_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_6c12 {
    pub base: TaggedImpl_0_usize,
}

impl Tagged_Union_FixedArray_ByteArray {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_ByteArray(other: Tagged_ByteArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_ByteArray(other: Tagged_ReadOnly_ByteArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_Union_FixedArray_Weak_ByteArray {
    #[inline(always)]
    pub unsafe fn new_ClearedWeakValue(other: Tagged_ClearedWeakValue) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_ByteArray(other: Tagged_Weak_ByteArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_FixedArray_Weak_FixedArray {
    #[inline(always)]
    pub unsafe fn new_ClearedWeakValue(other: Tagged_ClearedWeakValue) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_FixedArray(other: Tagged_Weak_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_HeapObjectReference {
    #[inline(always)]
    pub unsafe fn new_ByteArray(other: Tagged_ByteArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_ByteArray(other: Tagged_ReadOnly_ByteArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_ByteArray(other: Tagged_Weak_ByteArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_FixedArray(other: Tagged_Weak_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_JSCallable {
    #[inline(always)]
    pub unsafe fn new_JSFunction(other: Tagged_JSFunction) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_60d8 {
    #[inline(always)]
    pub unsafe fn new_ByteArray(other: Tagged_ByteArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_ByteArray(other: Tagged_ReadOnly_ByteArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_5b2e {
    #[inline(always)]
    pub unsafe fn new_ClearedWeakValue(other: Tagged_ClearedWeakValue) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_ByteArray(other: Tagged_Weak_ByteArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_MaybeObject {
    #[inline(always)]
    pub unsafe fn new_ByteArray(other: Tagged_ByteArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_FeedbackVector(other: Tagged_FeedbackVector) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_FixedArray(other: Tagged_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_HeapNumber(other: Tagged_HeapNumber) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_JSObject(other: Tagged_JSObject) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Map(other: Tagged_Map) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_ByteArray(other: Tagged_ReadOnly_ByteArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_ByteArray(other: Tagged_Weak_ByteArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_FeedbackMetadata(other: Tagged_Weak_FeedbackMetadata) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_FixedArray(other: Tagged_Weak_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_HeapNumber(other: Tagged_Weak_HeapNumber) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_JSReceiver(other: Tagged_Weak_JSReceiver) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_Script(other: Tagged_Weak_Script) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_1f9b {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_PropertyArray(other: Tagged_ReadOnly_PropertyArray) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_8d14 {
    #[inline(always)]
    pub unsafe fn new_Weak_TrustedFixedArray(other: Tagged_Weak_TrustedFixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Smi_TrustedObject {
    #[inline(always)]
    pub unsafe fn new_DebugInfo(other: Tagged_DebugInfo) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Smi_Weak_FixedArray {
    #[inline(always)]
    pub unsafe fn new_ClearedWeakValue(other: Tagged_ClearedWeakValue) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(other: Tagged_Smi) -> Self { Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) } }

    #[inline(always)]
    pub unsafe fn new_Weak_FixedArray(other: Tagged_Weak_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_af7b {
    #[inline(always)]
    pub unsafe fn new_JSReceiver(other: Tagged_JSReceiver) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_Weak_FixedArray_ByteArray {
    #[inline(always)]
    pub unsafe fn new_ByteArray(other: Tagged_ByteArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ClearedWeakValue(other: Tagged_ClearedWeakValue) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_ByteArray(other: Tagged_ReadOnly_ByteArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_FixedArray(other: Tagged_Weak_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_6c12 {
    #[inline(always)]
    pub unsafe fn new_ClearedWeakValue(other: Tagged_ClearedWeakValue) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_ByteArray(other: Tagged_Weak_ByteArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }

    #[inline(always)]
    pub unsafe fn new_Weak_FixedArray(other: Tagged_Weak_FixedArray) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}

impl Tagged_Union_FixedArray_ByteArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Union_FixedArray_Weak_ByteArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

impl Tagged_Union_FixedArray_Weak_FixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

impl Tagged_60d8 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_5b2e {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

impl Tagged_JSPrimitive {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_Map_Weak_Map {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

impl Tagged_Union_Smi_Map {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_ReadOnly_FixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Object::new_usize(ptr) } }
}

impl Tagged_Union_Smi_Weak_FixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

impl Tagged_Union_Weak_FixedArray_ByteArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

impl Tagged_6c12 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: TaggedImpl_0_usize::new_usize(ptr) } }
}

// Generic Tagged<T> for any T that is a subclass of HeapObject. There are
// separate Tagged<T> specialaizations for T==Smi and T==Object, so we know that
// all other Tagged<T> are definitely pointers and not Smis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_DeleteNative {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_DeleteCounter {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Managed_WithSharedManagedTag {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_TrustedManaged_DeleteCounter {
    pub base: Tagged_HeapObject,
}

impl Tagged_FeedbackMetadata {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_String_ {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn op_assign_ReadOnly_InternalizedString(
        this: *mut Self,
        other: Tagged_ReadOnly_InternalizedString,
    ) -> *mut Self {
        *this = Self::new_ReadOnly_InternalizedString(other);
        this
    }
}

impl Tagged_OrderedHashMap {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_ReadOnly_OrderedHashMap(other: Tagged_ReadOnly_OrderedHashMap) -> Self {
        Self { base: other.base.base }
    }
}

impl Tagged_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_OrderedHashSet(other: Tagged_ReadOnly_OrderedHashSet) -> Self {
        Self { base: other.base.base }
    }
}

impl Tagged_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_OrderedNameDictionary(other: Tagged_ReadOnly_OrderedNameDictionary) -> Self {
        Self { base: other.base.base }
    }
}

impl Tagged_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut Managed_WithSharedManagedTag { self.ToRawPtr() }
}

impl Tagged_TrustedManaged_DeleteCounter {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut TrustedManaged_DeleteCounter { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_DeleteNative {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_DeleteCounter {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_TrustedManaged_DeleteCounter {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut Managed_WithSharedManagedTag {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut Managed_WithSharedManagedTag
    }
}

impl Tagged_TrustedManaged_DeleteCounter {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut TrustedManaged_DeleteCounter {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut TrustedManaged_DeleteCounter
    }
}

// Specialized Tagged<T> for read-only references to T, which are known to be
// subclasses of HeapObject in ReadOnlySpace.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_HeapObject {
    pub base: Tagged_HeapObject,
}

impl Tagged_ReadOnly_HeapObject {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_ReadOnly_ByteArray(other: Tagged_ReadOnly_ByteArray) -> Self { Self { base: other.base.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(other: Tagged_ReadOnly_FixedArray) -> Self { Self { base: other.base.base } }

    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

// Specialized Tagged<T> for weak references to T, which are known to be
// subclasses of HeapObject (Smis can't be weak).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_ByteArray {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_FeedbackMetadata {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_FixedArray {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_HeapNumber {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_JSReceiver {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_Script {
    pub base: Tagged_Weak_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_Weak_TrustedFixedArray {
    pub base: Tagged_Weak_HeapObject,
}

impl Tagged_Weak_ByteArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_FeedbackMetadata {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_FixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_HeapNumber {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_JSReceiver {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_Script {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

impl Tagged_Weak_TrustedFixedArray {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_Weak_HeapObject::new(ptr) } }
}

#[inline]
pub unsafe fn MakeWeak_ByteArray(value: Tagged_ByteArray) -> Tagged_Weak_ByteArray {
    Tagged_Weak_ByteArray::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_FeedbackMetadata(value: Tagged_FeedbackMetadata) -> Tagged_Weak_FeedbackMetadata {
    Tagged_Weak_FeedbackMetadata::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_FixedArray(value: Tagged_FixedArray) -> Tagged_Weak_FixedArray {
    Tagged_Weak_FixedArray::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_HeapNumber(value: Tagged_HeapNumber) -> Tagged_Weak_HeapNumber {
    Tagged_Weak_HeapNumber::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_JSReceiver(value: Tagged_JSReceiver) -> Tagged_Weak_JSReceiver {
    Tagged_Weak_JSReceiver::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_Script(value: Tagged_Script) -> Tagged_Weak_Script {
    Tagged_Weak_Script::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeWeak_TrustedFixedArray(value: Tagged_TrustedFixedArray) -> Tagged_Weak_TrustedFixedArray {
    Tagged_Weak_TrustedFixedArray::new(value.base.base.ptr() | kWeakHeapObjectTag as usize)
}

#[inline]
pub unsafe fn MakeStrong_b80c(value: Tagged_6c12) -> Tagged_Union_FixedArray_ByteArray {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    Tagged_Union_FixedArray_ByteArray::new(value.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize)
}

#[inline]
pub unsafe fn MakeStrong_Weak_ByteArray(value: Tagged_Weak_ByteArray) -> Tagged_ByteArray {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    Tagged_ByteArray::new_usize(value.base.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize)
}

#[inline]
pub unsafe fn MakeStrong_Weak_FixedArray(value: Tagged_Weak_FixedArray) -> Tagged_FixedArray {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    Tagged_FixedArray::new_usize(value.base.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize)
}

#[inline]
pub unsafe fn MakeStrong_Weak_HeapObject(value: Tagged_Weak_HeapObject) -> Tagged_HeapObject {
    // Clearing the weak tag bit would clobber Smi payload bit 1 under 31-bit Smi
    // tagging.
    Tagged_HeapObject::new_usize(value.base.ptr() & (!kWeakHeapObjectTag | kHeapObjectTag) as usize)
}
