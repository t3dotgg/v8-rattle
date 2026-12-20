// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/compressed-slots-inl.h, src/objects/compressed-slots.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::src::base::atomic_utils::{AsAtomicImpl, AsAtomicImplCastHelper};
use crate::src::common::globals::{HeapObjectReferenceType, PtrComprCageBase};
use crate::src::common::ptr_compr::{
    CompressObject, DecompressTagged, ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl,
};
use crate::src::objects::tagged_impl;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{
    SlotBase, SlotBaseCompressedHeapObjectSlot, SlotBaseCompressedMaybeObjectSlot, SlotBaseCompressedObjectSlot,
};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedHeapObjectReference, TaggedMaybeObject, TaggedObject};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{UnionHeapObject, UnionHeapObjectWeakHeapObject};

/// A CompressedObjectSlot instance describes a kTaggedSize-sized field ("slot")
/// holding a compressed tagged pointer (smi or heap object).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedObjectSlot {
    pub base: SlotBaseCompressedObjectSlot,
}

impl CompressedObjectSlot {
    pub const CAN_BE_WEAK: bool = false;

    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBaseCompressedObjectSlot::new(ptr) } }

    #[inline]
    pub unsafe fn from_tagged_impl(member: *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) -> Self {
        Self {
            base: SlotBaseCompressedObjectSlot::new(
                TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location_const(member) as usize,
            ),
        }
    }

    #[inline]
    pub unsafe fn from_slot_base<T: Copy>(slot: SlotBase<T, u32, 4>) -> Self {
        Self { base: SlotBaseCompressedObjectSlot::new(slot.address()) }
    }
}

pub trait New: Sized {
    unsafe fn new(address: usize) -> Self;
}

impl New for CompressedObjectSlot {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { CompressedObjectSlot::new(ptr) }
}

pub trait New_2: Sized {
    unsafe fn new(member: *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) -> Self;
}

impl New_2 for CompressedObjectSlot {
    #[inline(always)]
    unsafe fn new(member: *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) -> Self {
        CompressedObjectSlot::from_tagged_impl(member)
    }
}

/// A CompressedMaybeObjectSlot instance describes a kTaggedSize-sized field
/// ("slot") holding a possibly-weak compressed tagged pointer
/// (think: Tagged<MaybeObject>).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedMaybeObjectSlot {
    pub base: SlotBaseCompressedMaybeObjectSlot,
}

impl CompressedMaybeObjectSlot {
    pub const CAN_BE_WEAK: bool = true;

    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBaseCompressedMaybeObjectSlot::new(ptr) } }

    #[inline]
    pub unsafe fn from_tagged_impl(member: *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) -> Self {
        Self {
            base: SlotBaseCompressedMaybeObjectSlot::new(
                TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location_const(member) as usize,
            ),
        }
    }

    #[inline]
    pub unsafe fn from_slot_base<T: Copy>(slot: SlotBase<T, u32, 4>) -> Self {
        Self { base: SlotBaseCompressedMaybeObjectSlot::new(slot.address()) }
    }
}

impl New for CompressedMaybeObjectSlot {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { CompressedMaybeObjectSlot::new(ptr) }
}

impl New_2 for CompressedMaybeObjectSlot {
    #[inline(always)]
    unsafe fn new(member: *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) -> Self {
        CompressedMaybeObjectSlot::from_tagged_impl(member)
    }
}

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
    pub base: SlotBaseCompressedHeapObjectSlot,
}

impl CompressedHeapObjectSlot {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SlotBaseCompressedHeapObjectSlot::new(NULL_ADDRESS) } }

    #[inline]
    pub unsafe fn with_slot<T: Copy>(slot: SlotBase<T, u32, 4>) -> Self {
        Self { base: SlotBaseCompressedHeapObjectSlot::new(slot.address()) }
    }
}

pub trait New_3: Sized {
    unsafe fn new() -> Self;
}

impl New_3 for CompressedHeapObjectSlot {
    #[inline(always)]
    unsafe fn new() -> Self { CompressedHeapObjectSlot::new() }
}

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
    pub _of: std::marker::PhantomData<(CompressionScheme, TObject, Subclass)>,
}

pub type OffHeapCompressedObjectSlotBaseInstructionStreamSlot = OffHeapCompressedObjectSlotBase<
    ExternalCodeCompressionScheme,
    TaggedObject,
    OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
>;

pub type OffHeapCompressedObjectSlotBaseOffHeapObjectSlot = OffHeapCompressedObjectSlotBase<
    V8HeapCompressionSchemeImpl<MainCage>,
    TaggedObject,
    OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
>;

pub type OffHeapCompressedObjectSlotBaseProtectedPointerSlot = OffHeapCompressedObjectSlotBase<
    V8HeapCompressionSchemeImpl<TrustedCage>,
    TaggedObject,
    OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
>;

pub type OffHeapCompressedObjectSlotBaseProtectedMaybeObjectSlot = OffHeapCompressedObjectSlotBase<
    V8HeapCompressionSchemeImpl<TrustedCage>,
    TaggedMaybeObject,
    OffHeapCompressedMaybeObjectSlot,
>;

impl<CompressionScheme: Copy, TObject: Copy, Subclass: Copy>
    OffHeapCompressedObjectSlotBase<CompressionScheme, TObject, Subclass>
{
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self {
        Self { base: SlotBase::<Subclass, u32, 4>::new(ptr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn load_with_cage_base(self, cage_base: PtrComprCageBase) -> TObject
    where
        TObject: tagged_impl::New<usize>,
        CompressionScheme: DecompressTagged,
    {
        let value = *self.base.location();
        <TObject as tagged_impl::New<usize>>::new(<CompressionScheme as DecompressTagged>::decompress_tagged(value))
    }

    #[inline]
    pub unsafe fn relaxed_load(self) -> TObject
    where
        TObject: tagged_impl::New<usize>,
        CompressionScheme: DecompressTagged,
    {
        let value = AsAtomicImpl::<i32>::relaxed_load_u32(self.base.location()) as i32;
        <TObject as tagged_impl::New<usize>>::new(<CompressionScheme as DecompressTagged>::decompress_tagged(
            value as u32,
        ))
    }

    /// TODO(saelo): same as in CompressedObjectSlot, consider removing the load
    /// variant with a PtrComprCageBase but instead adding one with an isolate
    /// parameter that simply forwards the parameterless variant.
    #[inline]
    pub unsafe fn relaxed_load_with_cage_base(self, cage_base: PtrComprCageBase) -> TObject
    where
        TObject: tagged_impl::New<usize>,
        CompressionScheme: DecompressTagged,
    {
        let value = AsAtomicImpl::<i32>::relaxed_load_u32(self.base.location()) as i32;
        <TObject as tagged_impl::New<usize>>::new(<CompressionScheme as DecompressTagged>::decompress_tagged(
            value as u32,
        ))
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
    pub _of: std::marker::PhantomData<CompressionScheme>,
}

impl<CompressionScheme: Copy> OffHeapCompressedObjectSlot<CompressionScheme> {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self {
        Self {
            base: OffHeapCompressedObjectSlotBase::<
                CompressionScheme,
                TaggedObject,
                OffHeapCompressedObjectSlot<CompressionScheme>,
            >::new(ptr),
            _of: std::marker::PhantomData,
        }
    }
}

impl OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>> {
    #[inline]
    pub unsafe fn from_u32(ptr: *const u32) -> Self {
        Self {
            base: OffHeapCompressedObjectSlotBaseOffHeapObjectSlot::new(ptr as usize),
            _of: std::marker::PhantomData,
        }
    }
}

impl<CompressionScheme: Copy> New for OffHeapCompressedObjectSlot<CompressionScheme> {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { OffHeapCompressedObjectSlot::<CompressionScheme>::new(ptr) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapCompressedMaybeObjectSlot {
    pub base: OffHeapCompressedObjectSlotBaseProtectedMaybeObjectSlot,
}

impl OffHeapCompressedMaybeObjectSlot {
    pub const CAN_BE_WEAK: bool = true;

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: OffHeapCompressedObjectSlotBaseProtectedMaybeObjectSlot::new(NULL_ADDRESS) }
    }

    #[inline]
    pub unsafe fn with_ptr(ptr: usize) -> Self {
        Self { base: OffHeapCompressedObjectSlotBaseProtectedMaybeObjectSlot::new(ptr) }
    }
}

impl New_3 for OffHeapCompressedMaybeObjectSlot {
    #[inline(always)]
    unsafe fn new() -> Self { OffHeapCompressedMaybeObjectSlot::new() }
}

impl New for OffHeapCompressedMaybeObjectSlot {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { OffHeapCompressedMaybeObjectSlot::with_ptr(ptr) }
}

impl CompressedObjectSlot {
    /// Compares memory representation of a value stored in the slot with given
    /// raw value without decompression.
    #[inline]
    pub unsafe fn contains_map_value(self, raw_value: usize) -> bool {
        let value = *self.base.location();
        value == raw_value as u32
    }

    /// TODO(leszeks): Consider deprecating the operator* load, and always pass the
    /// Isolate.
    #[inline]
    pub unsafe fn deref(self) -> TaggedObject {
        let value = *self.base.location();
        TaggedObject::with_o(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(value))
    }

    /// TODO(saelo): it would be nice if we could have two load variants: one that
    /// takes no arguments (which should normally be used), and one that takes an
    /// Isolate* or an IsolateForSandbox to be compatible with the
    /// TrustedPointerSlot. Then, all slots that contain HeapObject references
    /// would have at least a `load(isolate)` variant, and so could that could be
    /// used in cases where only the slots content matters.
    #[inline]
    pub unsafe fn load(self) -> TaggedObject {
        let value = *self.base.location() as i32;
        TaggedObject::with_o(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(value as u32))
    }

    #[inline]
    pub unsafe fn load_with_cage_base(self, cage_base: PtrComprCageBase) -> TaggedObject {
        let value = *self.base.location();
        TaggedObject::with_o(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(value))
    }

    #[inline]
    pub unsafe fn store(self, value: TaggedObject) {
        *self.base.location() = V8HeapCompressionSchemeImpl::<MainCage>::compress_object(value.base.ptr());
    }

    #[inline]
    pub unsafe fn store_map(self, map: Tagged<Map>) {
        // Simply forward to store because map packing is not supported with pointer
        // compression.
        self.store(TaggedObject::from_tagged_impl(map.base.base));
    }

    #[inline]
    pub unsafe fn acquire_load(self) -> TaggedObject {
        let value =
            AsAtomicImpl::<i32>::acquire_load::<u32, AsAtomicImplCastHelper<i32, u32>>(self.base.location()) as i32;
        TaggedObject::with_o(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(value as u32))
    }

    #[inline]
    pub unsafe fn relaxed_load(self) -> TaggedObject {
        let value = AsAtomicImpl::<i32>::relaxed_load_u32(self.base.location()) as i32;
        TaggedObject::with_o(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(value as u32))
    }

    #[inline]
    pub unsafe fn relaxed_load_with_cage_base(self, cage_base: PtrComprCageBase) -> TaggedObject {
        let value = AsAtomicImpl::<i32>::relaxed_load_u32(self.base.location()) as i32;
        TaggedObject::with_o(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(value as u32))
    }

    #[inline]
    pub unsafe fn relaxed_load_raw(self) -> u32 { AsAtomicImpl::<i32>::relaxed_load_u32(self.base.location()) }

    #[inline]
    pub unsafe fn raw_to_tagged(cage_base: PtrComprCageBase, raw: u32) -> TaggedObject {
        TaggedObject::with_o(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(raw))
    }

    #[inline]
    pub unsafe fn relaxed_store(self, value: TaggedObject) {
        let ptr = V8HeapCompressionSchemeImpl::<MainCage>::compress_object(value.base.ptr());
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(self.base.location(), ptr);
    }
}

impl CompressedMaybeObjectSlot {
    //
    // CompressedMaybeObjectSlot implementation.
    //

    #[inline]
    pub unsafe fn deref(self) -> TaggedMaybeObject {
        let value = *self.base.location();
        TaggedMaybeObject::with_ptr(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(value))
    }

    #[inline]
    pub unsafe fn load(self) -> TaggedMaybeObject {
        let value = *self.base.location();
        TaggedMaybeObject::with_ptr(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(value))
    }

    #[inline]
    pub unsafe fn load_with_cage_base(self, cage_base: PtrComprCageBase) -> TaggedMaybeObject {
        let value = *self.base.location();
        TaggedMaybeObject::with_ptr(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(value))
    }

    #[inline]
    pub unsafe fn store(self, value: TaggedMaybeObject) {
        *self.base.location() = V8HeapCompressionSchemeImpl::<MainCage>::compress_object(value.base.ptr());
    }

    #[inline]
    pub unsafe fn relaxed_load(self, cage_base: PtrComprCageBase) -> TaggedMaybeObject {
        let value = AsAtomicImpl::<i32>::relaxed_load_u32(self.base.location()) as i32;
        TaggedMaybeObject::with_ptr(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(value as u32))
    }

    #[inline]
    pub unsafe fn relaxed_load_raw(self) -> u32 { AsAtomicImpl::<i32>::relaxed_load_u32(self.base.location()) }

    #[inline]
    pub unsafe fn raw_to_tagged(cage_base: PtrComprCageBase, raw: u32) -> TaggedObject {
        TaggedObject::with_o(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(raw))
    }

    #[inline]
    pub unsafe fn relaxed_store(self, value: TaggedMaybeObject) {
        let ptr = V8HeapCompressionSchemeImpl::<MainCage>::compress_object(value.base.ptr());
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(self.base.location(), ptr);
    }
}

impl CompressedHeapObjectSlot {
    //
    // CompressedHeapObjectSlot implementation.
    //

    #[inline]
    pub unsafe fn deref(self) -> TaggedHeapObjectReference {
        let value = *self.base.location();
        cast::<TaggedMaybeObject, TaggedHeapObjectReference, UnionHeapObjectWeakHeapObject, UnionHeapObject>(
            TaggedMaybeObject::with_ptr(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(value)),
        )
    }

    #[inline]
    pub unsafe fn store(self, value: TaggedHeapObjectReference) {
        *self.base.location() = V8HeapCompressionSchemeImpl::<MainCage>::compress_object(value.base.ptr());
    }

    #[inline]
    pub unsafe fn to_heap_object(self) -> TaggedHeapObject {
        let value = *self.base.location();
        cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(V8HeapCompressionSchemeImpl::<
            MainCage,
        >::decompress_tagged(
            value
        )))
    }

    #[inline]
    pub unsafe fn store_heap_object(self, value: TaggedHeapObject) {
        *self.base.location() = V8HeapCompressionSchemeImpl::<MainCage>::compress_object(value.base.ptr());
    }
}

impl<TObject: Copy, Subclass: Copy>
    OffHeapCompressedObjectSlotBase<V8HeapCompressionSchemeImpl<TrustedCage>, TObject, Subclass>
{
    //
    // OffHeapCompressedObjectSlot/OffHeapCompressedMaybeObjectSlot implementation.
    //

    #[inline]
    pub unsafe fn load(self) -> TObject
    where
        TObject: tagged_impl::New<usize>,
    {
        let value = *self.base.location();
        <TObject as tagged_impl::New<usize>>::new(V8HeapCompressionSchemeImpl::<TrustedCage>::decompress_tagged(value))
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
        *self.base.location() = V8HeapCompressionSchemeImpl::<T>::compress_object(value.base.ptr());
    }
}

impl OffHeapCompressedObjectSlotBaseProtectedMaybeObjectSlot {
    #[inline]
    pub unsafe fn store_trusted_space_compression_scheme(self, value: TaggedMaybeObject) {
        *self.base.location() = V8HeapCompressionSchemeImpl::<TrustedCage>::compress_object(value.base.ptr());
    }

    #[inline]
    pub unsafe fn relaxed_store_trusted_space_compression_scheme(self, value: TaggedMaybeObject) {
        let ptr = V8HeapCompressionSchemeImpl::<TrustedCage>::compress_object(value.base.ptr());
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(self.base.location(), ptr);
    }
}

impl OffHeapCompressedObjectSlotBaseProtectedPointerSlot {
    #[inline]
    pub unsafe fn acquire_load(self) -> TaggedObject {
        let value =
            AsAtomicImpl::<i32>::acquire_load::<u32, AsAtomicImplCastHelper<i32, u32>>(self.base.location()) as i32;
        TaggedObject::with_o(V8HeapCompressionSchemeImpl::<TrustedCage>::decompress_tagged(value as u32))
    }
}

impl OffHeapCompressedObjectSlotBaseOffHeapObjectSlot {
    #[inline]
    pub unsafe fn acquire_load_with_cage_base(self, cage_base: PtrComprCageBase) -> TaggedObject {
        let value =
            AsAtomicImpl::<i32>::acquire_load::<u32, AsAtomicImplCastHelper<i32, u32>>(self.base.location()) as i32;
        TaggedObject::with_o(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(value as u32))
    }

    #[inline]
    pub unsafe fn release_store(self, value: TaggedObject) {
        let ptr = V8HeapCompressionSchemeImpl::<MainCage>::compress_object(value.base.ptr());
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(self.base.location(), ptr);
    }
}

impl<CompressionScheme: Copy>
    OffHeapCompressedObjectSlotBase<CompressionScheme, TaggedObject, OffHeapCompressedObjectSlot<CompressionScheme>>
{
    #[inline]
    pub unsafe fn relaxed_store(self, value: TaggedObject)
    where
        CompressionScheme: CompressObject,
    {
        let ptr = <CompressionScheme as CompressObject>::compress_object(value.base.ptr());
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(self.base.location(), ptr);
    }
}
