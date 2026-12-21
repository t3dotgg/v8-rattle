// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/compressed-slots-inl.h, src/objects/compressed-slots.h

use std::marker::PhantomData;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::common::globals::{HeapObjectReferenceType, PtrComprCageBase};
use crate::src::common::ptr_compr::{
    DecompressTagged, ExternalCodeCompressionScheme, TrustedSpaceCompressionScheme, V8HeapCompressionScheme,
    V8HeapCompressionSchemeImpl,
};
use crate::src::heap::weak_object_worklists;
use crate::src::objects::casting;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{New, SlotBase};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{HeapObjectReference, MaybeObject};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::HEAP_OBJECT_TAG, include::v8_internal::HEAP_OBJECT_TAG_MASK};

/// A CompressedObjectSlot instance describes a kTaggedSize-sized field ("slot")
/// holding a compressed tagged pointer (smi or heap object).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedObjectSlot {
    pub base: SlotBase<CompressedObjectSlot, u32, 4>,
}

rt::derives!(CompressedObjectSlot, base: SlotBase<CompressedObjectSlot, u32, 4>);

impl CompressedObjectSlot {
    pub const CAN_BE_WEAK: bool = false;

    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase::new(ptr) } }

    #[inline]
    pub unsafe fn from_tagged_impl(member: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>) -> Self {
        Self { base: SlotBase::new(member.ptr_location().raw() as usize) }
    }

    #[inline]
    pub unsafe fn from_slot_base<T: Copy>(slot: SlotBase<T, u32, 4>) -> Self {
        Self { base: SlotBase::new(slot.address()) }
    }
}

rt::forward!(CompressedObjectSlot as New: new(ptr: usize) -> Self = Self::new);

/// A CompressedMaybeObjectSlot instance describes a kTaggedSize-sized field
/// ("slot") holding a possibly-weak compressed tagged pointer
/// (think: Tagged<MaybeObject>).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedMaybeObjectSlot {
    pub base: SlotBase<CompressedMaybeObjectSlot, u32, 4>,
}

rt::derives!(CompressedMaybeObjectSlot, base: SlotBase<CompressedMaybeObjectSlot, u32, 4>);

impl CompressedMaybeObjectSlot {
    pub const CAN_BE_WEAK: bool = true;

    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase::new(ptr) } }

    #[inline]
    pub unsafe fn from_tagged_impl(member: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>) -> Self {
        Self { base: SlotBase::new(member.ptr_location().raw() as usize) }
    }

    #[inline]
    pub unsafe fn from_slot_base<T: Copy>(slot: SlotBase<T, u32, 4>) -> Self {
        Self { base: SlotBase::new(slot.address()) }
    }
}

rt::forward!(CompressedMaybeObjectSlot as New: new(ptr: usize) -> Self = Self::new);

/// A CompressedHeapObjectSlot instance describes a kTaggedSize-sized field
/// ("slot") holding a weak or strong compressed pointer to a heap object (think:
/// Tagged<HeapObjectReference>).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
/// In case it is known that that slot contains a strong heap object pointer,
/// to_heap_object() can be used to retrieve that heap object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedHeapObjectSlot {
    pub base: SlotBase<CompressedHeapObjectSlot, u32, 4>,
}

rt::derives!(CompressedHeapObjectSlot, base: SlotBase<CompressedHeapObjectSlot, u32, 4>);

impl CompressedHeapObjectSlot {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SlotBase::new(NULL_ADDRESS) } }

    #[inline]
    pub unsafe fn with_slot<T: Copy>(slot: SlotBase<T, u32, 4>) -> Self { Self { base: SlotBase::new(slot.address()) } }
}

rt::forward!(CompressedHeapObjectSlot as weak_object_worklists::New: new() -> Self = Self::new);

/// An OffHeapCompressedObjectSlot instance describes a kTaggedSize-sized field
/// ("slot") holding a compressed tagged pointer (smi or heap object).
/// Unlike CompressedObjectSlot, it does not assume that the slot is on the heap,
/// and so does not provide an operator* with implicit Isolate* calculation.
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using load() and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapCompressedObjectSlotBase<CompressionScheme, TObject, Subclass> {
    pub base: SlotBase<Subclass, u32, 4>,
    pub _of: PhantomData<(CompressionScheme, TObject, Subclass)>,
}

rt::derives!([CompressionScheme: Copy, TObject: Copy, Subclass: Copy] OffHeapCompressedObjectSlotBase<CompressionScheme, TObject, Subclass>, base: SlotBase<Subclass, u32, 4>);

pub type OffHeapCompressedObjectSlotBaseTrustedSpaceCompressionScheme = OffHeapCompressedObjectSlotBase<
    TrustedSpaceCompressionScheme,
    TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ProtectedMaybeObjectSlot,
>;

impl<CompressionScheme: Copy, TObject: Copy, Subclass: Copy>
    OffHeapCompressedObjectSlotBase<CompressionScheme, TObject, Subclass>
{
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase::new(ptr), _of: PhantomData } }

    #[inline]
    pub unsafe fn load_with_cage_base(self, cage_base: PtrComprCageBase) -> TObject
    where
        TObject: casting::New<usize>,
        CompressionScheme: DecompressTagged,
    {
        let value = *self.location();
        <TObject as casting::New<usize>>::new(<CompressionScheme as DecompressTagged>::decompress_tagged(value))
    }

    #[inline]
    pub unsafe fn relaxed_load(self) -> TObject
    where
        TObject: casting::New<usize>,
        CompressionScheme: DecompressTagged,
    {
        let value = AsAtomic32::relaxed_load_u32(self.location()) as i32;
        <TObject as casting::New<usize>>::new(<CompressionScheme as DecompressTagged>::decompress_tagged(value as u32))
    }

    /// TODO(saelo): same as in CompressedObjectSlot, consider removing the load
    /// variant with a PtrComprCageBase but instead adding one with an isolate
    /// parameter that simply forwards the parameterless variant.
    #[inline]
    pub unsafe fn relaxed_load_with_cage_base(self, cage_base: PtrComprCageBase) -> TObject
    where
        TObject: casting::New<usize>,
        CompressionScheme: DecompressTagged,
    {
        let value = AsAtomic32::relaxed_load_u32(self.location()) as i32;
        <TObject as casting::New<usize>>::new(<CompressionScheme as DecompressTagged>::decompress_tagged(value as u32))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapCompressedObjectSlot<CompressionScheme> {
    pub base: OffHeapCompressedObjectSlotBase<
        CompressionScheme,
        TaggedObject,
        OffHeapCompressedObjectSlot<CompressionScheme>,
    >,
    pub _of: PhantomData<CompressionScheme>,
}

rt::derives!([CompressionScheme: Copy] OffHeapCompressedObjectSlot<CompressionScheme>, base: OffHeapCompressedObjectSlotBase<CompressionScheme, TaggedObject, OffHeapCompressedObjectSlot<CompressionScheme>>);

pub type InstructionStreamSlot = OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>;

pub type OffHeapObjectSlot = OffHeapCompressedObjectSlot<V8HeapCompressionScheme>;

pub type ProtectedPointerSlot = OffHeapCompressedObjectSlot<TrustedSpaceCompressionScheme>;

impl<CompressionScheme: Copy> OffHeapCompressedObjectSlot<CompressionScheme> {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: OffHeapCompressedObjectSlotBase::new(ptr), _of: PhantomData } }
}

impl OffHeapObjectSlot {
    #[inline]
    pub unsafe fn from_u32(ptr: Ptr<u32>) -> Self {
        Self { base: OffHeapCompressedObjectSlotBase::new(ptr.raw() as usize), _of: PhantomData }
    }
}

impl<CompressionScheme: Copy> New for OffHeapCompressedObjectSlot<CompressionScheme> {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { OffHeapCompressedObjectSlot::<CompressionScheme>::new(ptr) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedMaybeObjectSlot {
    pub base: OffHeapCompressedObjectSlotBaseTrustedSpaceCompressionScheme,
}

rt::derives!(ProtectedMaybeObjectSlot, base: OffHeapCompressedObjectSlotBaseTrustedSpaceCompressionScheme);

impl ProtectedMaybeObjectSlot {
    pub const CAN_BE_WEAK: bool = true;

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: OffHeapCompressedObjectSlotBaseTrustedSpaceCompressionScheme::new(NULL_ADDRESS) }
    }

    #[inline]
    pub unsafe fn with_ptr(ptr: usize) -> Self {
        Self { base: OffHeapCompressedObjectSlotBaseTrustedSpaceCompressionScheme::new(ptr) }
    }
}

rt::forward!(ProtectedMaybeObjectSlot as weak_object_worklists::New: new() -> Self = Self::new);
rt::forward!(ProtectedMaybeObjectSlot as New: new(ptr: usize) -> Self = Self::with_ptr);

impl CompressedObjectSlot {
    /// Compares memory representation of a value stored in the slot with given
    /// raw value without decompression.
    #[inline]
    pub unsafe fn contains_map_value(self, raw_value: usize) -> bool {
        rt::dcheck!(!false);
        let value = *self.location();
        value == raw_value as u32
    }

    /// TODO(leszeks): Consider deprecating the operator* load, and always pass the
    /// Isolate.
    #[inline]
    pub unsafe fn deref(self) -> TaggedObject {
        let value = *self.location();
        TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(value))
    }

    /// TODO(saelo): it would be nice if we could have two load variants: one that
    /// takes no arguments (which should normally be used), and one that takes an
    /// Isolate* or an IsolateForSandbox to be compatible with the
    /// TrustedPointerSlot. Then, all slots that contain HeapObject references
    /// would have at least a `load(isolate)` variant, and so could that could be
    /// used in cases where only the slots content matters.
    #[inline]
    pub unsafe fn load(self) -> TaggedObject {
        let value = *self.location() as i32;
        TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(value as u32))
    }

    #[inline]
    pub unsafe fn load_with_cage_base(self, cage_base: PtrComprCageBase) -> TaggedObject {
        let value = *self.location();
        TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(value))
    }

    #[inline]
    pub unsafe fn store(self, value: TaggedObject) {
        *self.location().m() = V8HeapCompressionScheme::compress_object(value.ptr());
    }

    #[inline]
    pub unsafe fn store_map(self, map: Tagged<Map>) {
        // Simply forward to store because map packing is not supported with pointer
        // compression.
        rt::dcheck!(!false);
        self.store(TaggedObject::from_tagged_impl(map.base.base));
    }

    #[inline]
    pub unsafe fn acquire_load(self) -> TaggedObject {
        let value = AsAtomic32::acquire_load::<_, AsAtomicImplCastHelper<i32, u32>>(self.location()) as i32;
        TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(value as u32))
    }

    #[inline]
    pub unsafe fn relaxed_load(self) -> TaggedObject {
        let value = AsAtomic32::relaxed_load_u32(self.location()) as i32;
        TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(value as u32))
    }

    #[inline]
    pub unsafe fn relaxed_load_with_cage_base(self, cage_base: PtrComprCageBase) -> TaggedObject {
        let value = AsAtomic32::relaxed_load_u32(self.location()) as i32;
        TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(value as u32))
    }

    #[inline]
    pub unsafe fn relaxed_load_raw(self) -> u32 { AsAtomic32::relaxed_load_u32(self.location()) }

    #[inline]
    pub unsafe fn raw_to_tagged(cage_base: PtrComprCageBase, raw: u32) -> TaggedObject {
        TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(raw))
    }

    #[inline]
    pub unsafe fn relaxed_store(self, value: TaggedObject) {
        let ptr = V8HeapCompressionScheme::compress_object(value.ptr());
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(self.location(), ptr);
    }
}

impl CompressedMaybeObjectSlot {
    //
    // CompressedMaybeObjectSlot implementation.

    #[inline]
    pub unsafe fn deref(self) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let value = *self.location();
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
            V8HeapCompressionScheme::decompress_tagged(value),
        )
    }

    #[inline]
    pub unsafe fn load(self) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let value = *self.location();
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
            V8HeapCompressionScheme::decompress_tagged(value),
        )
    }

    #[inline]
    pub unsafe fn load_with_cage_base(
        self,
        cage_base: PtrComprCageBase,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let value = *self.location();
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
            V8HeapCompressionScheme::decompress_tagged(value),
        )
    }

    #[inline]
    pub unsafe fn store(
        self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        *self.location().m() = V8HeapCompressionScheme::compress_object(value.ptr());
    }

    #[inline]
    pub unsafe fn relaxed_load(
        self,
        cage_base: PtrComprCageBase,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let value = AsAtomic32::relaxed_load_u32(self.location()) as i32;
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
            V8HeapCompressionScheme::decompress_tagged(value as u32),
        )
    }

    #[inline]
    pub unsafe fn relaxed_load_raw(self) -> u32 { AsAtomic32::relaxed_load_u32(self.location()) }

    #[inline]
    pub unsafe fn raw_to_tagged(cage_base: PtrComprCageBase, raw: u32) -> TaggedObject {
        TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(raw))
    }

    #[inline]
    pub unsafe fn relaxed_store(
        self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        let ptr = V8HeapCompressionScheme::compress_object(value.ptr());
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(self.location(), ptr);
    }
}

impl CompressedHeapObjectSlot {
    //
    // CompressedHeapObjectSlot implementation.

    #[inline]
    pub unsafe fn deref(
        self,
    ) -> TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let value = *self.location();
        cast::<HeapObjectReference, MaybeObject, _, _>(TaggedUnion::<
            MaybeObject,
            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
        >::with_ptr(V8HeapCompressionScheme::decompress_tagged(
            value,
        )))
    }

    #[inline]
    pub unsafe fn store(
        self,
        value: TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        *self.location().m() = V8HeapCompressionScheme::compress_object(value.ptr());
    }

    #[inline]
    pub unsafe fn to_heap_object(self) -> TaggedHeapObject {
        let value = *self.location();
        rt::dcheck!((value as isize & HEAP_OBJECT_TAG_MASK) == HEAP_OBJECT_TAG as isize);
        cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(value)))
    }

    #[inline]
    pub unsafe fn store_heap_object(self, value: TaggedHeapObject) {
        *self.location().m() = V8HeapCompressionScheme::compress_object(value.base.ptr());
    }
}

impl<TObject: Copy, Subclass: Copy> OffHeapCompressedObjectSlotBase<TrustedSpaceCompressionScheme, TObject, Subclass> {
    //
    // OffHeapCompressedObjectSlot/OffHeapCompressedMaybeObjectSlot implementation.

    #[inline]
    pub unsafe fn load(self) -> TObject
    where
        TObject: casting::New<usize>,
    {
        let value = *self.location();
        <TObject as casting::New<usize>>::new(TrustedSpaceCompressionScheme::decompress_tagged(value))
    }
}

impl<T: Copy>
    OffHeapCompressedObjectSlotBase<
        V8HeapCompressionSchemeImpl<T>,
        TaggedObject,
        OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<T>>,
    >
{
    #[inline]
    pub unsafe fn store(self, value: TaggedObject) {
        *self.location().m() = V8HeapCompressionSchemeImpl::<T>::compress_object(value.ptr());
    }
}

impl OffHeapCompressedObjectSlotBaseTrustedSpaceCompressionScheme {
    #[inline]
    pub unsafe fn store(
        self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        *self.base.location().m() = TrustedSpaceCompressionScheme::compress_object(value.ptr());
    }

    #[inline]
    pub unsafe fn relaxed_store(
        self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        let ptr = TrustedSpaceCompressionScheme::compress_object(value.ptr());
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(self.base.location(), ptr);
    }
}

impl OffHeapCompressedObjectSlotBase<TrustedSpaceCompressionScheme, TaggedObject, ProtectedPointerSlot> {
    #[inline]
    pub unsafe fn acquire_load(self) -> TaggedObject {
        let value = AsAtomic32::acquire_load::<_, AsAtomicImplCastHelper<i32, u32>>(self.location()) as i32;
        TaggedObject::with_usize(TrustedSpaceCompressionScheme::decompress_tagged(value as u32))
    }
}

impl OffHeapCompressedObjectSlotBase<V8HeapCompressionScheme, TaggedObject, OffHeapObjectSlot> {
    #[inline]
    pub unsafe fn acquire_load_with_cage_base(self, cage_base: PtrComprCageBase) -> TaggedObject {
        let value = AsAtomic32::acquire_load::<_, AsAtomicImplCastHelper<i32, u32>>(self.location()) as i32;
        TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(value as u32))
    }

    #[inline]
    pub unsafe fn release_store(self, value: TaggedObject) {
        let ptr = V8HeapCompressionScheme::compress_object(value.ptr());
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(self.location(), ptr);
    }
}

pub trait CompressObject: Sized {
    unsafe fn compress_object(tagged: usize) -> u32;
}

impl<CompressionScheme: Copy>
    OffHeapCompressedObjectSlotBase<CompressionScheme, TaggedObject, OffHeapCompressedObjectSlot<CompressionScheme>>
{
    #[inline]
    pub unsafe fn relaxed_store(self, value: TaggedObject)
    where
        CompressionScheme: CompressObject,
    {
        let ptr = <CompressionScheme as CompressObject>::compress_object(value.ptr());
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(self.location(), ptr);
    }
}
