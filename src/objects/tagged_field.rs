// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-field-inl.h, src/objects/tagged-field.h

use std::marker::PhantomData;
use crate::lib::atomic::{MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base, atomic};
use crate::src::base::small_vector;
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::common::code_memory_access;
use crate::src::common::globals::{HeapObjectReferenceType, RelaxedStoreTag};
use crate::src::common::ptr_compr::{
    DecompressTagged, ExternalCodeCompressionScheme, MainCage, TrustedSpaceCompressionScheme, V8HeapCompressionScheme,
    V8HeapCompressionSchemeImpl,
};
use crate::src::heap::heap_write_barrier;
use crate::src::numbers::hash_seed::HashSeedData;
use crate::src::objects::bit_field_group;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::call_site_info::CallSiteInfoFlags;
use crate::src::objects::casting::New;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::CompressObject;
use crate::src::objects::debug_objects::{DebugInfoFlags, DebuggerHints, StackFrameInfoFlags};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::hole::TheHole;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::JSArrayBufferView;
use crate::src::objects::js_date_time_format::JSDateTimeFormatFlags;
use crate::src::objects::js_display_names::JSDisplayNamesFlags;
use crate::src::objects::js_disposable_stack::JSDisposableStackBaseStatus;
use crate::src::objects::js_duration_format::{DisplayFlags, StyleFlags};
use crate::src::objects::js_list_format::JSListFormatFlags;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_plural_rules::JSPluralRulesFlags;
use crate::src::objects::js_promise::JSPromiseFlags;
use crate::src::objects::js_regexp::IrRegExpDataBits;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormatFlags;
use crate::src::objects::js_segment_iterator::JSSegmentIteratorFlags;
use crate::src::objects::js_segmenter::JSSegmenterFlags;
use crate::src::objects::js_segments::JSSegmentsFlags;
use crate::src::objects::js_weak_refs::JSFinalizationRegistryFlags;
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObjectFlags;
use crate::src::objects::prototype_info::PrototypeInfoFlags;
use crate::src::objects::script::ScriptFlags;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequestFlags, SourceTextModuleFlags};
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion, Weak,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::{ObjectTemplateInfoFlags, TemplateInfoFlags};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{Union3, Union4};
use crate::src::utils::boxed_float::Float64;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember<T, CompressionScheme = V8HeapCompressionSchemeImpl<MainCage>> {
    pub base: TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
    pub _of: PhantomData<(T, CompressionScheme)>,
}

rt::derives!([T: Copy, CompressionScheme: Copy] TaggedMember<T, CompressionScheme>, base: TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>);

pub type TaggedMemberMap = TaggedMember<Union4<JSReceiver, Map, Tuple2, TheHole>>;

pub type TaggedMemberCell = TaggedMember<Union3<Smi, Cell, Weak<JSArrayBufferView>>>;

pub type TaggedMemberHeapNumber = TaggedMember<Union4<Smi, HeapNumber, BigInt, Undefined>>;

pub type TaggedMemberSwissNameDictionary =
    TaggedMember<Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>>;

pub type TaggedMemberTrustedObject =
    TaggedMember<Union3<Smi, TrustedObject, Weak<TrustedObject>>, TrustedSpaceCompressionScheme>;

impl<T: Copy> TaggedMember<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct<U: Copy>(&self, value: TaggedSmi)
    where
        Self: RelaxedStoreNoWriteBarrier<TaggedUnion<T, U>>,
        U: New<usize>,
    {
        *self.p().cast::<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>().m() =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        self.store_no_write_barrier::<TaggedUnion<T, U>>(TaggedUnion::<T, U>::from_tagged_smi(value));
    }

    #[inline]
    pub unsafe fn construct_from_read_only<U: Copy, V: Copy>(&self, value: TaggedReadOnly<ReadOnly<U>, Tagged<U>>)
    where
        Self: RelaxedStoreNoWriteBarrier<V>,
        V: small_vector::New<TaggedReadOnly<ReadOnly<U>, Tagged<U>>, ReadOnly<U>>,
    {
        *self.p().cast::<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>().m() =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        self.store_no_write_barrier::<V>(<V as small_vector::New<
            TaggedReadOnly<ReadOnly<U>, Tagged<U>>,
            ReadOnly<U>,
        >>::new(value));
    }

    #[inline]
    pub unsafe fn load_4(self) -> TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
    where
        TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>: New<usize>,
    {
        <TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as New<usize>>::new(
            Self::tagged_to_full(self.ptr()),
        )
    }

    #[inline]
    pub unsafe fn store_heap_object_ptr_3(
        &self,
        host: Ptr<HeapObject>,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        self.store_no_write_barrier(value);
        self.write_barrier(host, value, mode);
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier_tagged(&self, value: Tagged<T>) {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier_union(&self, value: TaggedUnion<T>) {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier_tagged_2(
        &self,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.ptr()),
        );
    }

    #[inline]
    pub unsafe fn write_barrier<U: Copy>(&self, host: Ptr<HeapObject>, value: U, mode: WriteBarrierMode)
    where
        heap_write_barrier::WriteBarrier: ForValue<U, T>,
    {
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(Tagged(host)));
        <heap_write_barrier::WriteBarrier as ForValue<U, T>>::for_value(host, self.p().cast(), value, mode);
    }
}

/// Stores a BitFieldGroup<Group, uint32_t> as a Smi. The bits must fit in
/// 31 bits. Torque uses SmiTagged<GroupName>, where GroupName extends uint31.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiBitFieldMember<Group> {
    pub base: TaggedMember<Smi>,
    pub _of: PhantomData<Group>,
}

rt::derives!([Group: Copy] SmiBitFieldMember<Group>, base: TaggedMember<Smi>);

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct UnalignedValueMember<T, const N: usize> {
    pub storage: [i8; N],
    pub _of: PhantomData<T>,
}

impl<T: Copy> UnalignedValueMember<T, 8> {
    #[inline]
    pub unsafe fn construct(&self, value: T)
    where
        Ptr<i8>: WriteUnalignedValue<T>,
    {
        self.set_value(value);
    }

    #[inline]
    pub unsafe fn value(&self) -> T
    where
        Ptr<i8>: ReadUnalignedValue<T>,
    {
        <Ptr<i8> as ReadUnalignedValue<T>>::read_unaligned_value(self.storage.p().cast())
    }

    #[inline]
    pub unsafe fn set_value(&self, value: T)
    where
        Ptr<i8>: WriteUnalignedValue<T>,
    {
        <Ptr<i8> as WriteUnalignedValue<T>>::write_unaligned_value(self.storage.p().cast(), value);
    }
}

impl UnalignedValueMember<HashSeedData, 32> {
    #[inline]
    pub unsafe fn address(&self) -> Ptr<HashSeedData> {
        // Only safe to call when the storage was aligned after all by careful
        // heap allocation.
        // DCHECK_EQ(reinterpret_cast<Address>(storage) % alignof(T), 0);
        self.storage.p().cast()
    }

    #[inline]
    pub unsafe fn address_mut(&self) -> Ptr<HashSeedData> {
        // Only safe to call when the storage was aligned after all by careful
        // heap allocation.
        // DCHECK_EQ(reinterpret_cast<Address>(storage) % alignof(T), 0);
        self.storage.p().cast()
    }
}

pub trait ReadUnalignedValue<V>: Sized {
    unsafe fn read_unaligned_value(p: Ptr<i8>) -> V;
}

pub trait WriteUnalignedValue<V>: Sized {
    unsafe fn write_unaligned_value(p: Ptr<i8>, value: V);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedDoubleMember {
    pub base: UnalignedValueMember<Float64, 8>,
}

rt::derives!(UnalignedDoubleMember, base: UnalignedValueMember<Float64, 8>);

impl UnalignedDoubleMember {
    #[inline]
    pub unsafe fn construct(&self, value: Float64) { UnalignedValueMember::<Float64, 8>::construct(self, value); }

    #[inline]
    pub unsafe fn construct_from_f64(&self, value: f64) {
        UnalignedValueMember::<Float64, 8>::construct(self, Float64::from_maybe_nan(value));
    }

    #[inline]
    pub unsafe fn value(&self) -> f64 { UnalignedValueMember::<Float64, 8>::value(self).get_scalar() }

    #[inline]
    pub unsafe fn set_value(&self, value: f64) {
        UnalignedValueMember::<Float64, 8>::set_value(self, Float64::from_maybe_nan(value));
    }

    #[inline]
    pub unsafe fn value_as_bits(&self) -> usize { UnalignedValueMember::<Float64, 8>::value(self).get_bits() }

    #[inline]
    pub unsafe fn set_value_as_bits(&self, value: usize) {
        UnalignedValueMember::<Float64, 8>::set_value(self, Float64::from_bits(value));
    }
}

const _: () = assert!(align_of::<UnalignedDoubleMember>() == align_of::<u32>());

const _: () = assert!(size_of::<UnalignedDoubleMember>() == size_of::<f64>());

/// JSDispatchHandleMember stores a 32-bit JSDispatchHandle as a member of a
/// HeapObject subclass. Explicit padding must be added to the containing
/// class on builds with TAGGED_SIZE == 8.
///
/// Use HeapObject::allocate_and_install_js_dispatch_handle() to install the handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchHandleMember {
    pub storage: atomic<u32, __atomic_base<u32>>,
}

impl JSDispatchHandleMember {
    #[inline]
    pub unsafe fn new() -> Self { Self { storage: atomic::from_value(0) } }
}

const _: () = assert!(size_of::<JSDispatchHandleMember>() == size_of::<u32>());

// OFFSET_OF_DATA_START(T) returns the offset of the FLEXIBLE_ARRAY_MEMBER of
// the class T.

/// This helper static class represents a tagged field of type T at offset
/// kFieldOffset inside some host HeapObject.
/// For full-pointer mode this type adds no overhead but when pointer
/// compression is enabled such class allows us to use proper decompression
/// function depending on the field type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField<T, const FIELD_OFFSET: i32 = 0, CompressionScheme = V8HeapCompressionSchemeImpl<MainCage>> {
    pub _empty: u8,
    pub _of: PhantomData<(T, CompressionScheme)>,
}

impl<T: Copy, U: Copy> TaggedMember<T, V8HeapCompressionSchemeImpl<U>> {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize
    where
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        <V8HeapCompressionSchemeImpl<U> as DecompressTagged>::decompress_tagged(tagged_value)
    }

    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionSchemeImpl::<U>::compress_object(value) }

    #[inline]
    pub unsafe fn construct_with_witness<V: Copy>(&self, witness: Ptr<AllocationWitness>, value: V)
    where
        Self: StoreWithHost<V>,
    {
        *self.p().cast::<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>().m() =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        <Self as StoreWithHost<V>>::store(self, witness.object(), value, witness.write_barrier_mode());
    }

    #[inline]
    pub unsafe fn load(self) -> Tagged<T>
    where
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        Tagged::with_ptr(Self::tagged_to_full(self.ptr()))
    }

    #[inline]
    pub unsafe fn load_2(self) -> TaggedUnion<T>
    where
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        TaggedUnion::with_ptr_2(Self::tagged_to_full(self.ptr()))
    }

    #[inline]
    pub unsafe fn load_3(self) -> TaggedUnion<T, TaggedObject>
    where
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        TaggedUnion::with_ptr_2(Self::tagged_to_full(self.ptr()))
    }

    #[inline]
    pub unsafe fn store(&self, host: Ptr<HeapObject>, value: Tagged<T>, mode: WriteBarrierMode)
    where
        Self: WriteBarrier<Tagged<T>>,
    {
        self.store_no_write_barrier(value);
        <Self as WriteBarrier<Tagged<T>>>::write_barrier(self, host, value, mode);
    }

    #[inline]
    pub unsafe fn store_heap_object_ptr(&self, host: Ptr<HeapObject>, value: TaggedUnion<T>, mode: WriteBarrierMode)
    where
        Self: WriteBarrier<TaggedUnion<T>>,
    {
        self.store_no_write_barrier(value);
        <Self as WriteBarrier<TaggedUnion<T>>>::write_barrier(self, host, value, mode);
    }

    #[inline]
    pub unsafe fn store_heap_object_ptr_2(
        &self,
        host: Ptr<HeapObject>,
        value: TaggedUnion<T, TaggedObject>,
        mode: WriteBarrierMode,
    ) where
        Self: WriteBarrier<TaggedUnion<T, TaggedObject>>,
    {
        self.store_no_write_barrier(value);
        <Self as WriteBarrier<TaggedUnion<T, TaggedObject>>>::write_barrier(self, host, value, mode);
    }

    #[inline]
    pub unsafe fn relaxed_load<V: Copy>(&self) -> V
    where
        V: New<usize>,
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        <V as New<usize>>::new(Self::tagged_to_full(AsAtomic32::relaxed_load(self.ptr_location())))
    }

    #[inline]
    pub unsafe fn relaxed_store<V: Copy>(&self, host: Ptr<HeapObject>, value: V, mode: WriteBarrierMode)
    where
        Self: RelaxedStoreNoWriteBarrier<V> + WriteBarrier<V>,
    {
        <Self as RelaxedStoreNoWriteBarrier<V>>::relaxed_store_no_write_barrier(self, value);
        <Self as WriteBarrier<V>>::write_barrier(self, host, value, mode);
    }

    #[inline]
    pub unsafe fn acquire_load<V: Copy>(&self) -> V
    where
        V: New<usize>,
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        <V as New<usize>>::new(Self::tagged_to_full(AsAtomic32::acquire_load_const(self.ptr_location())))
    }

    #[inline]
    pub unsafe fn release_store<V: Copy>(&self, host: Ptr<HeapObject>, value: V, mode: WriteBarrierMode)
    where
        Self: ReleaseStoreNoWriteBarrier<V> + WriteBarrier<V>,
    {
        <Self as ReleaseStoreNoWriteBarrier<V>>::release_store_no_write_barrier(self, value);
        <Self as WriteBarrier<V>>::write_barrier(self, host, value, mode);
    }

    #[inline]
    pub unsafe fn store_no_write_barrier<V: Copy>(&self, value: V)
    where
        Self: RelaxedStoreNoWriteBarrier<V>,
    {
        <Self as RelaxedStoreNoWriteBarrier<V>>::relaxed_store_no_write_barrier(self, value);
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier(&self, value: Tagged<T>) {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier_tagged(&self, value: TaggedUnion<T>) {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier_tagged_2(&self, value: TaggedUnion<T, TaggedObject>) {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.ptr()),
        );
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier_tagged_3(
        &self,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.ptr()),
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier(&self, value: TaggedUnion<T, TaggedObject>) {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.ptr()),
        );
    }
}

impl TaggedMember<Smi> {
    #[inline]
    // DCHECK(HAS_SMI_TAG(tagged_value));
    pub unsafe fn tagged_to_full_smi(tagged_value: u32) -> usize {
        V8HeapCompressionScheme::decompress_tagged_signed(tagged_value)
    }

    #[inline]
    pub unsafe fn construct_from_smi(&self, value: TaggedSmi) {
        *self.p().cast::<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>().m() =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        self.store_no_write_barrier(value);
    }

    #[inline]
    pub unsafe fn load_smi(self) -> TaggedSmi { TaggedSmi::with_ptr(Self::tagged_to_full_smi(self.ptr())) }

    #[inline]
    pub unsafe fn store_smi(&self, host: Ptr<HeapObject>, value: TaggedSmi, mode: WriteBarrierMode) {
        self.store_no_write_barrier(value);
    }

    #[inline]
    pub unsafe fn relaxed_load_smi(&self) -> TaggedSmi {
        TaggedSmi::with_ptr(Self::tagged_to_full_smi(AsAtomic32::relaxed_load(self.ptr_location())))
    }

    #[inline]
    pub unsafe fn relaxed_store_smi(&self, host: Ptr<HeapObject>, value: TaggedSmi, mode: WriteBarrierMode) {
        self.relaxed_store_no_write_barrier_smi(value);
    }

    #[inline]
    pub unsafe fn acquire_load_smi(&self) -> TaggedSmi {
        TaggedSmi::with_ptr(Self::tagged_to_full_smi(AsAtomic32::acquire_load_const(self.ptr_location())))
    }

    #[inline]
    pub unsafe fn release_store_smi(&self, host: Ptr<HeapObject>, value: TaggedSmi, mode: WriteBarrierMode) {
        self.release_store_no_write_barrier_smi(value);
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier_smi(&self, value: TaggedSmi) {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.ptr()),
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier_smi(&self, value: TaggedSmi) {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.ptr()),
        );
    }
}

impl TaggedMember<Object> {
    #[inline]
    pub unsafe fn construct_from_object(&self, value: TaggedSmi) {
        *self.p().cast::<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>().m() =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        self.store_no_write_barrier(TaggedObject::from_tagged_impl(value.base));
    }

    #[inline]
    pub unsafe fn construct_with_witness_object(
        &self,
        witness: Ptr<AllocationWitness>,
        value: TaggedObject,
        p3: RelaxedStoreTag,
    ) {
        *self.p().cast::<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>().m() =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        self.relaxed_store(witness.object(), value, witness.write_barrier_mode());
    }

    #[inline]
    pub unsafe fn load_object(self) -> TaggedObject { TaggedObject::with_usize(Self::tagged_to_full(self.ptr())) }

    #[inline]
    pub unsafe fn store_object(&self, host: Ptr<HeapObject>, value: TaggedObject, mode: WriteBarrierMode) {
        self.store_no_write_barrier(value);
        self.write_barrier(host, value, mode);
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier_object(&self, value: TaggedObject) {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.ptr()),
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier_object(&self, value: TaggedObject) {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.ptr()),
        );
    }
}

impl TaggedMember<HeapObject> {
    #[inline]
    pub unsafe fn construct_from_read_only_undefined(
        &self,
        value: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
    ) {
        *self.p().cast::<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>().m() =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        self.store_no_write_barrier(value.base.base);
    }

    #[inline]
    pub unsafe fn load_heap_object(self) -> TaggedHeapObject {
        TaggedHeapObject::with_ptr(Self::tagged_to_full(self.ptr()))
    }

    #[inline]
    pub unsafe fn store_heap_object(&self, host: Ptr<HeapObject>, value: TaggedHeapObject, mode: WriteBarrierMode) {
        self.store_no_write_barrier(value);
        self.write_barrier(host, value, mode);
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier_heap_object(&self, value: TaggedHeapObject) {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier_heap_object(&self, value: TaggedHeapObject) {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.ptr_location_mut(),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember<Object> {
    #[inline]
    pub unsafe fn construct_from_read_only_2<U: Copy>(&self, value: TaggedReadOnly<ReadOnly<U>, Tagged<U>>) {
        *self.p().cast::<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>().m() =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        self.store_no_write_barrier(TaggedObject::from_tagged_impl(value.base.base.base));
    }
}

pub trait StoreWithHost<T>: Sized {
    unsafe fn store(&self, host: Ptr<HeapObject>, value: T, mode: WriteBarrierMode);
}

pub trait WriteBarrier<T>: Sized {
    unsafe fn write_barrier(&self, host: Ptr<HeapObject>, value: T, mode: WriteBarrierMode);
}

impl<T: Copy, U: Copy> StoreWithHost<Tagged<T>> for TaggedMember<T, V8HeapCompressionSchemeImpl<U>>
where
    Self: WriteBarrier<Tagged<T>>,
{
    #[inline(always)]
    unsafe fn store(&self, host: Ptr<HeapObject>, value: Tagged<T>, mode: WriteBarrierMode) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::store(self, host, value, mode)
    }
}

rt::forward!(TaggedMember<Object> as StoreWithHost<TaggedObject>: store(&self, host: Ptr<HeapObject>, value: TaggedObject, mode: WriteBarrierMode) = Self::store_object);

impl<T: Copy, U: Copy> StoreWithHost<TaggedUnion<T>> for TaggedMember<T, V8HeapCompressionSchemeImpl<U>>
where
    Self: WriteBarrier<TaggedUnion<T>>,
{
    #[inline(always)]
    unsafe fn store(&self, host: Ptr<HeapObject>, value: TaggedUnion<T>, mode: WriteBarrierMode) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::store_heap_object_ptr(self, host, value, mode)
    }
}

impl<T: Copy, U: Copy> StoreWithHost<TaggedUnion<T, TaggedObject>> for TaggedMember<T, V8HeapCompressionSchemeImpl<U>>
where
    Self: WriteBarrier<TaggedUnion<T, TaggedObject>>,
{
    #[inline(always)]
    unsafe fn store(&self, host: Ptr<HeapObject>, value: TaggedUnion<T, TaggedObject>, mode: WriteBarrierMode) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::store_heap_object_ptr_2(self, host, value, mode)
    }
}

pub trait RelaxedStoreNoWriteBarrier<T>: Sized {
    unsafe fn relaxed_store_no_write_barrier(&self, value: T);
}

pub trait ReleaseStoreNoWriteBarrier<T>: Sized {
    unsafe fn release_store_no_write_barrier(&self, value: T);
}

impl<T: Copy, U: Copy> RelaxedStoreNoWriteBarrier<Tagged<T>> for TaggedMember<T, V8HeapCompressionSchemeImpl<U>> {
    #[inline(always)]
    unsafe fn relaxed_store_no_write_barrier(&self, value: Tagged<T>) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::relaxed_store_no_write_barrier(self, value)
    }
}

rt::forward!(TaggedMember<HeapObject> as RelaxedStoreNoWriteBarrier<TaggedHeapObject>: relaxed_store_no_write_barrier(&self, value: TaggedHeapObject) = Self::relaxed_store_no_write_barrier_heap_object);
rt::forward!(TaggedMember<Object> as RelaxedStoreNoWriteBarrier<TaggedObject>: relaxed_store_no_write_barrier(&self, value: TaggedObject) = Self::relaxed_store_no_write_barrier_object);
rt::forward!(TaggedMember<Smi> as RelaxedStoreNoWriteBarrier<TaggedSmi>: relaxed_store_no_write_barrier(&self, value: TaggedSmi) = Self::relaxed_store_no_write_barrier_smi);

impl<T: Copy, U: Copy> RelaxedStoreNoWriteBarrier<TaggedUnion<T>> for TaggedMember<T, V8HeapCompressionSchemeImpl<U>> {
    #[inline(always)]
    unsafe fn relaxed_store_no_write_barrier(&self, value: TaggedUnion<T>) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::relaxed_store_no_write_barrier_tagged(self, value)
    }
}

impl<T: Copy, U: Copy> RelaxedStoreNoWriteBarrier<TaggedUnion<T, TaggedObject>>
    for TaggedMember<T, V8HeapCompressionSchemeImpl<U>>
{
    #[inline(always)]
    unsafe fn relaxed_store_no_write_barrier(&self, value: TaggedUnion<T, TaggedObject>) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::relaxed_store_no_write_barrier_tagged_2(self, value)
    }
}

impl<T: Copy, U: Copy>
    RelaxedStoreNoWriteBarrier<TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>
    for TaggedMember<T, V8HeapCompressionSchemeImpl<U>>
{
    #[inline(always)]
    unsafe fn relaxed_store_no_write_barrier(
        &self,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::relaxed_store_no_write_barrier_tagged_3(self, value)
    }
}

impl<T: Copy> ReleaseStoreNoWriteBarrier<Tagged<T>> for TaggedMember<T> {
    #[inline(always)]
    unsafe fn release_store_no_write_barrier(&self, value: Tagged<T>) {
        <TaggedMember<T>>::release_store_no_write_barrier_tagged(self, value)
    }
}

rt::forward!(TaggedMember<HeapObject> as ReleaseStoreNoWriteBarrier<TaggedHeapObject>: release_store_no_write_barrier(&self, value: TaggedHeapObject) = Self::release_store_no_write_barrier_heap_object);
rt::forward!(TaggedMember<Object> as ReleaseStoreNoWriteBarrier<TaggedObject>: release_store_no_write_barrier(&self, value: TaggedObject) = Self::release_store_no_write_barrier_object);

impl<T: Copy> ReleaseStoreNoWriteBarrier<TaggedUnion<T>> for TaggedMember<T> {
    #[inline(always)]
    unsafe fn release_store_no_write_barrier(&self, value: TaggedUnion<T>) {
        <TaggedMember<T>>::release_store_no_write_barrier_union(self, value)
    }
}

impl<T: Copy, U: Copy> ReleaseStoreNoWriteBarrier<TaggedUnion<T, TaggedObject>>
    for TaggedMember<T, V8HeapCompressionSchemeImpl<U>>
{
    #[inline(always)]
    unsafe fn release_store_no_write_barrier(&self, value: TaggedUnion<T, TaggedObject>) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::release_store_no_write_barrier(self, value)
    }
}

impl<T: Copy> ReleaseStoreNoWriteBarrier<TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>
    for TaggedMember<T>
{
    #[inline(always)]
    unsafe fn release_store_no_write_barrier(
        &self,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        <TaggedMember<T>>::release_store_no_write_barrier_tagged_2(self, value)
    }
}

pub trait ForValue<T, T_2>: Sized {
    unsafe fn for_value(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: T,
        mode: WriteBarrierMode,
    );
}

pub trait ForProtectedPointer<T, T_2>: Sized {
    unsafe fn for_protected_pointer(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: T,
        mode: WriteBarrierMode,
    );
}

impl<T: Copy> TaggedMember<T, TrustedSpaceCompressionScheme> {
    #[inline]
    pub unsafe fn write_barrier<U: Copy>(&self, host: Ptr<HeapObject>, value: U, mode: WriteBarrierMode)
    where
        heap_write_barrier::WriteBarrier: ForProtectedPointer<U, T>,
    {
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(Tagged(host)));
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        <heap_write_barrier::WriteBarrier as ForProtectedPointer<U, T>>::for_protected_pointer(
            host,
            self.p().cast(),
            value,
            mode,
        );
    }
}

impl<U: Copy, T: Copy> WriteBarrier<U> for TaggedMember<T>
where
    heap_write_barrier::WriteBarrier: ForValue<U, T>,
{
    #[inline(always)]
    unsafe fn write_barrier(&self, host: Ptr<HeapObject>, value: U, mode: WriteBarrierMode) {
        <TaggedMember<T>>::write_barrier::<U>(self, host, value, mode)
    }
}

impl<U: Copy, T: Copy> WriteBarrier<U> for TaggedMember<T, TrustedSpaceCompressionScheme>
where
    heap_write_barrier::WriteBarrier: ForProtectedPointer<U, T>,
{
    #[inline(always)]
    unsafe fn write_barrier(&self, host: Ptr<HeapObject>, value: U, mode: WriteBarrierMode) {
        TaggedMember::<T, TrustedSpaceCompressionScheme>::write_barrier::<U>(self, host, value, mode)
    }
}

impl<Group: Copy> SmiBitFieldMember<Group> {
    #[inline]
    pub unsafe fn construct(&self, value: Group)
    where
        Self: Store<Group>,
    {
        *self.p().cast::<TaggedMember<Smi>>().m() = TaggedMember::new();
        <Self as Store<Group>>::store(self, value);
    }

    #[inline]
    pub unsafe fn load(self) -> Group
    where
        Group: bit_field_group::New<u32>,
    {
        <Group as bit_field_group::New<u32>>::new(Smi::to31_bit_pattern(TaggedObject::from_tagged_impl(
            self.base.load_smi().base,
        )))
    }

    #[inline]
    pub unsafe fn relaxed_load(&self) -> Group
    where
        Group: bit_field_group::New<u32>,
    {
        <Group as bit_field_group::New<u32>>::new(Smi::to31_bit_pattern(TaggedObject::from_tagged_impl(
            <TaggedMember<Smi>>::relaxed_load_smi(self).base,
        )))
    }
}

pub trait Store<Group>: Sized {
    unsafe fn store(&self, value: Group);
}

impl SmiBitFieldMember<ScriptFlags> {
    #[inline]
    pub unsafe fn construct_script_flags(&self, value: ScriptFlags, p2: RelaxedStoreTag) {
        *self.p().cast::<TaggedMember<Smi>>().m() = TaggedMember::new();
        self.relaxed_store(value);
    }

    #[inline]
    pub unsafe fn relaxed_store(&self, value: ScriptFlags) {
        self.relaxed_store_no_write_barrier_smi(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<CallSiteInfoFlags> {
    #[inline]
    pub unsafe fn store(&self, value: CallSiteInfoFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<DebuggerHints> {
    #[inline]
    pub unsafe fn store(&self, value: DebuggerHints) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<IrRegExpDataBits> {
    #[inline]
    pub unsafe fn store(&self, value: IrRegExpDataBits) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<JSDateTimeFormatFlags> {
    #[inline]
    pub unsafe fn store(&self, value: JSDateTimeFormatFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<JSDisplayNamesFlags> {
    #[inline]
    pub unsafe fn store(&self, value: JSDisplayNamesFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<JSDisposableStackBaseStatus> {
    #[inline]
    pub unsafe fn store(&self, value: JSDisposableStackBaseStatus) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<DisplayFlags> {
    #[inline]
    pub unsafe fn store(&self, value: DisplayFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<StyleFlags> {
    #[inline]
    pub unsafe fn store(&self, value: StyleFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<JSFinalizationRegistryFlags> {
    #[inline]
    pub unsafe fn store(&self, value: JSFinalizationRegistryFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<JSListFormatFlags> {
    #[inline]
    pub unsafe fn store(&self, value: JSListFormatFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<JSPluralRulesFlags> {
    #[inline]
    pub unsafe fn store(&self, value: JSPluralRulesFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<JSPromiseFlags> {
    #[inline]
    pub unsafe fn store(&self, value: JSPromiseFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<JSRelativeTimeFormatFlags> {
    #[inline]
    pub unsafe fn store(&self, value: JSRelativeTimeFormatFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<JSSegmentIteratorFlags> {
    #[inline]
    pub unsafe fn store(&self, value: JSSegmentIteratorFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<JSSegmenterFlags> {
    #[inline]
    pub unsafe fn store(&self, value: JSSegmenterFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<JSSegmentsFlags> {
    #[inline]
    pub unsafe fn store(&self, value: JSSegmentsFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<ModuleRequestFlags> {
    #[inline]
    pub unsafe fn store(&self, value: ModuleRequestFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<ObjectTemplateInfoFlags> {
    #[inline]
    pub unsafe fn store(&self, value: ObjectTemplateInfoFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<PropertyDescriptorObjectFlags> {
    #[inline]
    pub unsafe fn store(&self, value: PropertyDescriptorObjectFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<PrototypeInfoFlags> {
    #[inline]
    pub unsafe fn store(&self, value: PrototypeInfoFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<SourceTextModuleFlags> {
    #[inline]
    pub unsafe fn store(&self, value: SourceTextModuleFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<StackFrameInfoFlags> {
    #[inline]
    pub unsafe fn store(&self, value: StackFrameInfoFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl SmiBitFieldMember<TemplateInfoFlags> {
    #[inline]
    pub unsafe fn store(&self, value: TemplateInfoFlags) {
        self.store_no_write_barrier::<TaggedSmi>(Smi::from31_bit_pattern(value.value() as i32));
    }
}

rt::forward!(SmiBitFieldMember<CallSiteInfoFlags> as Store<CallSiteInfoFlags>: store(&self, value: CallSiteInfoFlags) = Self::store);
rt::forward!(SmiBitFieldMember<ModuleRequestFlags> as Store<ModuleRequestFlags>: store(&self, value: ModuleRequestFlags) = Self::store);
rt::forward!(SmiBitFieldMember<PropertyDescriptorObjectFlags> as Store<PropertyDescriptorObjectFlags>: store(&self, value: PropertyDescriptorObjectFlags) = Self::store);
rt::forward!(SmiBitFieldMember<PrototypeInfoFlags> as Store<PrototypeInfoFlags>: store(&self, value: PrototypeInfoFlags) = Self::store);
rt::forward!(SmiBitFieldMember<StackFrameInfoFlags> as Store<StackFrameInfoFlags>: store(&self, value: StackFrameInfoFlags) = Self::store);

impl SmiBitFieldMember<DebugInfoFlags> {
    #[inline]
    pub unsafe fn relaxed_store(&self, value: DebugInfoFlags) {
        self.relaxed_store_no_write_barrier_smi(Smi::from31_bit_pattern(value.value() as i32));
    }
}

impl<T: Copy, const FIELD_OFFSET: i32, CompressionScheme: Copy> TaggedField<T, FIELD_OFFSET, CompressionScheme> {
    #[inline]
    pub unsafe fn address_2<const N: usize>(host: TaggedHeapObject, offset: i32) -> usize {
        host.address().wrapping_add(N).wrapping_add(offset as usize)
    }

    #[inline]
    pub unsafe fn location_2<const N: usize>(host: TaggedHeapObject, offset: i32) -> Ptr<u32> {
        Ptr::new(Self::address_2::<N>(host, offset) as *mut u32)
    }

    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize
    where
        CompressionScheme: DecompressTagged,
    {
        <CompressionScheme as DecompressTagged>::decompress_tagged(tagged_value)
    }

    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32
    where
        CompressionScheme: CompressObject,
    {
        <CompressionScheme as CompressObject>::compress_object(value)
    }

    #[inline]
    pub unsafe fn load<U: Copy, const N: usize>(host: TaggedHeapObject, offset: i32) -> U
    where
        U: New<usize>,
        CompressionScheme: DecompressTagged,
    {
        let value = *Self::location_2::<N>(host, offset);
        // DCHECK_NE(kFieldOffset + offset, offsetof(HeapObject, map));
        <U as New<usize>>::new(Self::tagged_to_full(value))
    }
}

impl<T: Copy, U: Copy> TaggedField<T, 0, V8HeapCompressionSchemeImpl<U>> {
    #[inline]
    pub unsafe fn address(host: TaggedHeapObject, offset: i32) -> usize { host.address().wrapping_add(offset as usize) }

    #[inline]
    pub unsafe fn location(host: TaggedHeapObject, offset: i32) -> Ptr<u32> {
        Ptr::new(Self::address(host, offset) as *mut u32)
    }

    #[inline]
    pub unsafe fn load_2<V: Copy>(host: TaggedHeapObject, offset: i32) -> V
    where
        V: New<usize>,
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        let value = *Self::location(host, offset);
        // DCHECK_NE(kFieldOffset + offset, offsetof(HeapObject, map));
        <V as New<usize>>::new(Self::tagged_to_full(value))
    }

    #[inline]
    pub unsafe fn store_i32<V: Copy>(host: TaggedHeapObject, offset: i32, value: V)
    where
        Self: RelaxedStore<V>,
    {
        <Self as RelaxedStore<V>>::relaxed_store(host, offset, value);
    }
}

impl<T: Copy, const FIELD_OFFSET: i32> TaggedField<T, FIELD_OFFSET> {
    #[inline]
    pub unsafe fn store<const N: usize>(host: TaggedHeapObject, value: Tagged<T>) {
        Self::relaxed_store::<N>(host, value);
    }
}

impl<const FIELD_OFFSET: i32> TaggedField<Object, FIELD_OFFSET> {
    #[inline]
    pub unsafe fn store_object<const N: usize>(host: TaggedHeapObject, value: TaggedObject) {
        Self::relaxed_store_object::<N>(host, value);
    }
}

pub trait RelaxedStore<T>: Sized {
    unsafe fn relaxed_store(host: TaggedHeapObject, offset: i32, value: T);
}

impl TaggedField<InstructionStream, 20, ExternalCodeCompressionScheme> {
    #[inline]
    pub unsafe fn relaxed_load(host: TaggedHeapObject, offset: i32) -> Tagged<InstructionStream> {
        let value = AsAtomic32::relaxed_load_u32(Self::location_2::<20>(host, offset)) as i32;
        // DCHECK_NE(kFieldOffset + offset, offsetof(HeapObject, map));
        Tagged::with_ptr(Self::tagged_to_full(value as u32))
    }
}

impl<T: Copy> TaggedField<T> {
    #[inline]
    pub unsafe fn relaxed_load<U: Copy>(host: TaggedHeapObject, offset: i32) -> U
    where
        U: New<usize>,
    {
        let value = AsAtomic32::relaxed_load_u32(Self::location(host, offset)) as i32;
        // DCHECK_NE(kFieldOffset + offset, offsetof(HeapObject, map));
        <U as New<usize>>::new(Self::tagged_to_full(value as u32))
    }
}

impl TaggedField<MapWord> {
    /// Note: Use these *_Map_Word methods only when loading a MapWord from a
    /// MapField.
    #[inline]
    pub unsafe fn relaxed_load_map_word(host: TaggedHeapObject) -> MapWord {
        let value = AsAtomic32::relaxed_load_u32(Self::location(host, 0)) as i32;
        MapWord::new(Self::tagged_to_full(value as u32))
    }

    #[inline]
    pub unsafe fn relaxed_store_map_word(host: TaggedHeapObject, value: MapWord) {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            Self::location(host, 0),
            Self::full_to_tagged(value.ptr()),
        );
    }

    #[inline]
    pub unsafe fn acquire_load_no_unpack(host: TaggedHeapObject, offset: i32) -> MapWord {
        let value =
            AsAtomic32::acquire_load::<_, AsAtomicImplCastHelper<i32, u32>>(Self::location(host, offset)) as i32;
        MapWord::new(Self::tagged_to_full(value as u32))
    }

    #[inline]
    pub unsafe fn release_store_map_word(host: TaggedHeapObject, value: MapWord) {
        let ptr = value.ptr();
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            Self::location(host, 0),
            Self::full_to_tagged(ptr),
        );
    }

    #[inline]
    pub unsafe fn relaxed_compare_and_swap(host: TaggedHeapObject, old: MapWord, value: MapWord) -> u32 {
        let old_value = Self::full_to_tagged(old.ptr());
        let new_value = Self::full_to_tagged(value.ptr());
        let result = AsAtomic32::relaxed_compare_and_swap(Self::location(host, 0), old_value, new_value);
        result
    }
}

impl TaggedField<Map> {
    #[inline]
    pub unsafe fn relaxed_store_map_word(host: TaggedHeapObject, value: Tagged<Map>) {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            Self::location(host, 0),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl<T: Copy, const FIELD_OFFSET: i32, U: Copy> TaggedField<T, FIELD_OFFSET, V8HeapCompressionSchemeImpl<U>> {
    #[inline]
    pub unsafe fn relaxed_store<const N: usize>(host: TaggedHeapObject, value: Tagged<T>) {
        let ptr = value.base.base.ptr();
        // DCHECK_NE(kFieldOffset, offsetof(HeapObject, map));
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            Self::location_2::<N>(host, 0),
            Self::full_to_tagged(ptr),
        );
    }
}

impl<const FIELD_OFFSET: i32, T: Copy> TaggedField<Object, FIELD_OFFSET, V8HeapCompressionSchemeImpl<T>> {
    #[inline]
    pub unsafe fn relaxed_store_object<const N: usize>(host: TaggedHeapObject, value: TaggedObject) {
        let ptr = value.ptr();
        // DCHECK_NE(kFieldOffset, offsetof(HeapObject, map));
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            Self::location_2::<N>(host, 0),
            Self::full_to_tagged(ptr),
        );
    }
}

impl<const FIELD_OFFSET: i32> TaggedField<Smi, FIELD_OFFSET> {
    #[inline]
    pub unsafe fn relaxed_store_smi<const N: usize>(host: TaggedHeapObject, value: TaggedSmi) {
        let ptr = value.ptr();
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            Self::location_2::<N>(host, 0),
            Self::full_to_tagged(ptr),
        );
    }
}

impl<T: Copy, const FIELD_OFFSET: i32, U: Copy, const N: usize> code_memory_access::RelaxedStore<Tagged<T>, N>
    for TaggedField<T, FIELD_OFFSET, V8HeapCompressionSchemeImpl<U>>
{
    #[inline(always)]
    unsafe fn relaxed_store(host: TaggedHeapObject, value: Tagged<T>) {
        TaggedField::<T, FIELD_OFFSET, V8HeapCompressionSchemeImpl<U>>::relaxed_store::<N>(host, value)
    }
}

impl<const FIELD_OFFSET: i32, T: Copy, const N: usize> code_memory_access::RelaxedStore<TaggedObject, N>
    for TaggedField<Object, FIELD_OFFSET, V8HeapCompressionSchemeImpl<T>>
{
    #[inline(always)]
    unsafe fn relaxed_store(host: TaggedHeapObject, value: TaggedObject) {
        TaggedField::<Object, FIELD_OFFSET, V8HeapCompressionSchemeImpl<T>>::relaxed_store_object::<N>(host, value)
    }
}

impl<T: Copy> TaggedField<Object, 0, V8HeapCompressionSchemeImpl<T>> {
    #[inline]
    pub unsafe fn relaxed_store_i32(host: TaggedHeapObject, offset: i32, value: TaggedObject) {
        let ptr = value.ptr();
        // DCHECK_NE(kFieldOffset + offset, offsetof(HeapObject, map));
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            Self::location(host, offset),
            Self::full_to_tagged(ptr),
        );
    }
}

impl TaggedField<TrustedObject, 0, TrustedSpaceCompressionScheme> {
    #[inline]
    pub unsafe fn relaxed_store_i32(host: TaggedHeapObject, offset: i32, value: Tagged<TrustedObject>) {
        let ptr = value.base.base.ptr();
        // DCHECK_NE(kFieldOffset + offset, offsetof(HeapObject, map));
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            Self::location(host, offset),
            Self::full_to_tagged(ptr),
        );
    }
}

impl<T: Copy> RelaxedStore<TaggedObject> for TaggedField<Object, 0, V8HeapCompressionSchemeImpl<T>> {
    #[inline(always)]
    unsafe fn relaxed_store(host: TaggedHeapObject, offset: i32, value: TaggedObject) {
        TaggedField::<Object, 0, V8HeapCompressionSchemeImpl<T>>::relaxed_store_i32(host, offset, value)
    }
}

rt::forward!(TaggedField<TrustedObject, 0, TrustedSpaceCompressionScheme> as RelaxedStore<Tagged<TrustedObject>>: relaxed_store(host: TaggedHeapObject, offset: i32, value: Tagged<TrustedObject>) = Self::relaxed_store_i32);

impl TaggedField<Object> {
    #[inline]
    pub unsafe fn acquire_load(host: TaggedHeapObject, offset: i32) -> TaggedObject {
        let value =
            AsAtomic32::acquire_load::<_, AsAtomicImplCastHelper<i32, u32>>(Self::location(host, offset)) as i32;
        // DCHECK_NE(kFieldOffset + offset, offsetof(HeapObject, map));
        TaggedObject::with_usize(Self::tagged_to_full(value as u32))
    }

    #[inline]
    pub unsafe fn seq_cst_load(host: TaggedHeapObject, offset: i32) -> TaggedObject {
        let value = AsAtomic32::seq_cst_load(Self::location(host, offset)) as i32;
        // DCHECK_NE(kFieldOffset + offset, offsetof(HeapObject, map));
        TaggedObject::with_usize(Self::tagged_to_full(value as u32))
    }
}

impl TaggedField<Code, 4, TrustedSpaceCompressionScheme> {
    #[inline]
    pub unsafe fn release_store(host: TaggedHeapObject, value: Tagged<Code>) {
        let ptr = value.base.base.ptr();
        // DCHECK_NE(kFieldOffset, offsetof(HeapObject, map));
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            Self::location_2::<4>(host, 0),
            Self::full_to_tagged(ptr),
        );
    }
}

impl TaggedField<Object, 20, ExternalCodeCompressionScheme> {
    #[inline]
    pub unsafe fn release_store(host: TaggedHeapObject, value: TaggedObject) {
        let ptr = value.ptr();
        // DCHECK_NE(kFieldOffset, offsetof(HeapObject, map));
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            Self::location_2::<20>(host, 0),
            Self::full_to_tagged(ptr),
        );
    }
}

impl TaggedField<Smi, 4> {
    #[inline]
    pub unsafe fn release_store(host: TaggedHeapObject, value: TaggedSmi) {
        let ptr = value.ptr();
        // DCHECK_NE(kFieldOffset, offsetof(HeapObject, map));
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            Self::location_2::<4>(host, 0),
            Self::full_to_tagged(ptr),
        );
    }
}

impl JSDispatchHandleMember {
    #[inline]
    pub unsafe fn relaxed_load(&self) -> JSDispatchHandle {
        JSDispatchHandle::new(self.storage.load(MEMORY_ORDER_RELAXED))
    }

    #[inline]
    pub unsafe fn acquire_load(&self) -> JSDispatchHandle {
        JSDispatchHandle::new(self.storage.load(MEMORY_ORDER_ACQUIRE))
    }

    /// Resets the handle to NULL_JS_DISPATCH_HANDLE. No write barrier (matches the
    /// semantics of clearing a dispatch handle on a dying object).
    #[inline]
    pub unsafe fn relaxed_clear(&self) { self.storage.store(0, MEMORY_ORDER_RELAXED); }

    /// Stores a new handle and emits the JSDispatchHandle write barrier.
    #[inline]
    pub unsafe fn release_store(&self, host: Ptr<HeapObject>, handle: JSDispatchHandle, mode: WriteBarrierMode) {
        self.storage.store(*handle.value_mut(), MEMORY_ORDER_RELEASE);
        heap_write_barrier::WriteBarrier::for_js_dispatch_handle_ptr(host, handle, mode);
    }
}
