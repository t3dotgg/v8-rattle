// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-array-inl.h, src/objects/fixed-array.cc, src/objects/fixed-array.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::optional_3;
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::base::logging::{check_le, cmp_gt_impl_lhs, fatal_no_security_impact, v8_fatal};
use crate::src::base::strong_alias::{SafeHeapObjectSize, eq_2};
use crate::src::codegen::compiler;
use crate::src::codegen::code_stub_assembler::OffsetOfDataStart;
use crate::src::codegen::compiler::Get;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationAlignment, AllocationHint, AllocationType, HeapObjectReferenceType,
    MAX_REGULAR_HEAP_OBJECT_SIZE, RELAXED_LOAD, RELAXED_STORE, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag,
    TAGGED_SIZE, UINT32_SIZE,
};
use crate::src::common::ptr_compr::TrustedSpaceCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle, handle_local_isolate};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle};
use crate::src::heap::factory::CopyElements;
use crate::src::heap::factory_base::MakeWithIsolate;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::objects::maybe_object;
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::casting::{cast, cast_ptr, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::contexts::{Context, ScriptContextTable};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::fixed_array_base::{FixedArrayBase, MAX_FIXED_ARRAY_CAPACITY, TrustedFixedArrayBase};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_the_hole_object;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionTrustedObject, Weak,
};
use crate::src::objects::tagged_field::{TaggedMember, TaggedMemberTrustedObject};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{MaybeObject, Union, Union3};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, get_read_only_roots};
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_stub_assembler::OffsetOfDataStart_2;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::transitions::TransitionArray;
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAX_INT};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase<Derived, ElementT_, Super = FixedArrayBase> {
    pub base: Super,
    pub _of: PhantomData<(Derived, ElementT_)>,
}

rt::derives!([Derived: Copy, ElementT_: Copy, Super: Copy] TaggedArrayBase<Derived, ElementT_, Super>, base: Super);

pub type TaggedArrayBaseProtectedFixedArray =
    TaggedArrayBase<ProtectedFixedArray, Union<Smi, TrustedObject>, TrustedFixedArrayBase>;

pub type TaggedArrayBaseProtectedWeakFixedArray =
    TaggedArrayBase<ProtectedWeakFixedArray, Union3<Smi, TrustedObject, Weak<TrustedObject>>, TrustedFixedArrayBase>;

impl<Derived: Copy, ElementT_: Copy, Super: Copy> TaggedArrayBase<Derived, ElementT_, Super> {
    #[inline(always)]
    pub unsafe fn derived_mut(&self) -> Ptr<Derived> { self.p().cast() }

    #[inline(always)]
    pub unsafe fn derived(&self) -> Ptr<Derived> { self.p().cast() }

    #[inline]
    pub unsafe fn capacity(&self) -> SafeHeapObjectSize
    where
        Self: CapacityField_2,
    {
        SafeHeapObjectSize::from_copy(*<Self as CapacityField_2>::capacity_field(self))
    }

    #[inline]
    pub unsafe fn capacity_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> SafeHeapObjectSize
    where
        Self: CapacityField_2,
    {
        SafeHeapObjectSize::new(AsAtomic32::acquire_load_const(<Self as CapacityField_2>::capacity_field(self)))
    }

    #[inline]
    pub unsafe fn set_capacity(&self, value: u32)
    where
        Self: CapacityField,
    {
        *<Self as CapacityField>::capacity_field(self).m() = value;
    }

    #[inline]
    pub unsafe fn set_capacity_with_release_store_tag(&self, value: u32, p2: ReleaseStoreTag)
    where
        Self: CapacityField,
    {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            <Self as CapacityField>::capacity_field(self),
            value,
        );
    }

    #[inline]
    pub unsafe fn size_for(capacity: i32) -> i32
    where
        Derived: OffsetOfDataStart,
    {
        <Derived as OffsetOfDataStart>::offset_of_data_start().wrapping_add(capacity.wrapping_mul(ELEMENT_SIZE))
    }

    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32
    where
        Derived: OffsetOfDataStart,
    {
        Self::size_for(index)
    }

    /// Due to right-trimming (which creates a filler object before publishing the
    /// length through a release-store, see Heap::right_trim_array), concurrent
    /// visitors need to read the length with acquire semantics.
    #[inline]
    pub unsafe fn allocated_size(&self) -> i32
    where
        Derived: OffsetOfDataStart,
        Self: CapacityField_2,
    {
        Self::size_for(*Ptr::to(&mut self.capacity_with_acquire_load_tag(ACQUIRE_LOAD)).value_move() as i32)
    }

    /// Gives access to raw memory which stores the array's data.
    #[inline]
    pub unsafe fn raw_field_of_first_element(&self) -> CompressedObjectSlot
    where
        Self: RawFieldOfElementAt,
    {
        <Self as RawFieldOfElementAt>::raw_field_of_element_at(self, 0)
    }

    pub unsafe fn allocate<const N: u16>(
        isolate: Ptr<Isolate>,
        capacity: u32,
        no_gc_out: Ptr<optional_3<DisallowGarbageCollection>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_2<Derived>
    where
        Derived: OffsetOfDataStart,
        Self: CapacityField,
    {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        // DCHECK_LE(capacity, kMaxCapacity);
        // DCHECK(!no_gc_out->has_value());
        let xs = unchecked_cast_heap_object::<Tagged<Derived>>(isolate.factory().allocate_raw_array(
            Self::size_for(capacity as i32),
            allocation,
            hint,
            AllocationAlignment::TaggedAligned,
        ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let map = cast::<Map, Object, _, Tagged<Map>>(roots.object_at(RootIndex::from_raw(N)));
        // DCHECK(ReadOnlyHeap::Contains(map));
        xs.arrow().cast::<HeapObject>().set_map_after_allocation::<Isolate>(
            isolate,
            map,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        xs.arrow().cast::<Self>().set_capacity(capacity);
        handle(xs, isolate)
    }

    pub unsafe fn allocate_local_isolate<const N: u16>(
        isolate: Ptr<LocalIsolate>,
        capacity: u32,
        no_gc_out: Ptr<optional_3<DisallowGarbageCollection>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_2<Derived>
    where
        Derived: OffsetOfDataStart,
        Self: CapacityField,
    {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        // DCHECK_LE(capacity, kMaxCapacity);
        // DCHECK(!no_gc_out->has_value());
        let xs = unchecked_cast_heap_object::<Tagged<Derived>>(isolate.factory().allocate_raw_array(
            Self::size_for(capacity as i32),
            allocation,
            hint,
            AllocationAlignment::TaggedAligned,
        ));
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        let map = cast::<Map, Object, _, Tagged<Map>>(roots.object_at(RootIndex::from_raw(N)));
        // DCHECK(ReadOnlyHeap::Contains(map));
        xs.arrow().cast::<HeapObject>().set_map_after_allocation::<LocalIsolate>(
            isolate,
            map,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        xs.arrow().cast::<Self>().set_capacity(capacity);
        handle_local_isolate(xs, isolate)
    }

    #[inline]
    pub unsafe fn new_capacity_for_index(index: u32, old_capacity: u32) -> u32 {
        // DCHECK_GE(index, old_capacity);
        // Note this is currently based on JSObject::new_elements_capacity.
        let mut capacity = old_capacity;
        loop {
            capacity = capacity.wrapping_add(capacity >> 1).wrapping_add(16);
            if capacity > index {
                break;
            }
        }
        capacity
    }
}

impl TaggedArrayBase<ArrayList, Object, HeapObject> {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().capacity.p() }

    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().capacity.p() }

    // Index is never supposed to be negative.
    // See https://crbug.com/441221573.

    #[inline]
    pub unsafe fn get(&self, index: u32) -> TaggedObject {
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived().objects().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_load::<TaggedObject>()
    }

    #[inline]
    pub unsafe fn set_value(&self, index: u32, value: TaggedObject, mode: WriteBarrierMode) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived_mut().objects_mut().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn copy_elements(
        isolate: Ptr<Isolate>,
        dst: Tagged<ArrayList>,
        dst_index: u32,
        src: Tagged<ArrayList>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        // DCHECK_GE(len, 0);
        // DCHECK(dst->is_in_bounds(dst_index));
        // DCHECK_LE(dst_index + len, dst->capacity().value());
        // DCHECK(src->is_in_bounds(src_index));
        // DCHECK_LE(src_index + len, src->capacity().value());
        let dst_slot = CompressedObjectSlot::from_tagged_impl(
            dst.objects_mut().cast::<TaggedMember<Object>>().offset(dst_index as isize).cast(),
        );
        let src_slot = CompressedObjectSlot::from_tagged_impl(
            src.objects_mut().cast::<TaggedMember<Object>>().offset(src_index as isize).cast(),
        );
        isolate.heap_mut().copy_range_compressed_object_slot(dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::from_tagged_impl(
            self.derived().objects().cast::<TaggedMember<Object>>().offset(index as isize).cast(),
        )
    }
}

impl TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell> {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().length.p() }

    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().length.p() }

    #[inline]
    pub unsafe fn get(&self, index: u32) -> Tagged<FeedbackCell> {
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived()
            .objects()
            .cast::<TaggedMember<FeedbackCell>>()
            .offset(index as isize)
            .relaxed_load::<Tagged<FeedbackCell>>()
    }

    #[inline]
    pub unsafe fn set_value(&self, index: u32, value: Tagged<FeedbackCell>, mode: WriteBarrierMode) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived_mut().objects_mut().cast::<TaggedMember<FeedbackCell>>().offset(index as isize).relaxed_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }
}

impl TaggedArrayBase<FixedArray, Object> {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().length.p() }

    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().length.p() }

    #[inline]
    pub unsafe fn get(&self, index: u32) -> TaggedObject {
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived().objects().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_load::<TaggedObject>()
    }

    #[inline]
    // DCHECK(is_in_bounds(index));
    pub unsafe fn get_with_relaxed_load_tag(&self, index: u32, p2: RelaxedLoadTag) -> TaggedObject {
        self.derived().objects().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_load::<TaggedObject>()
    }

    #[inline]
    // DCHECK(is_in_bounds(index));
    pub unsafe fn get_with_acquire_load_tag(&self, index: u32, p2: AcquireLoadTag) -> TaggedObject {
        self.derived().objects().cast::<TaggedMember<Object>>().offset(index as isize).acquire_load::<TaggedObject>()
    }

    #[inline]
    pub unsafe fn set_value(&self, index: u32, value: TaggedObject, mode: WriteBarrierMode) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived_mut().objects_mut().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    /// Move vs. Copy behaves like memmove vs. memcpy: for Move, the memory
    /// regions may overlap, for Copy they must not overlap.
    #[inline]
    pub unsafe fn move_elements(
        isolate: Ptr<Isolate>,
        dst: Tagged<FixedArray>,
        dst_index: u32,
        src: Tagged<FixedArray>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        // DCHECK_GE(len, 0);
        // DCHECK(dst->is_in_bounds(dst_index));
        // DCHECK_LE(dst_index + len, dst->ulength().value());
        // DCHECK(src->is_in_bounds(src_index));
        // DCHECK_LE(src_index + len, src->ulength().value());
        let dst_slot = CompressedObjectSlot::from_tagged_impl(
            dst.objects_mut().cast::<TaggedMember<Object>>().offset(dst_index as isize).cast(),
        );
        let src_slot = CompressedObjectSlot::from_tagged_impl(
            src.objects_mut().cast::<TaggedMember<Object>>().offset(src_index as isize).cast(),
        );
        isolate.heap_mut().move_range_compressed_object_slot(dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn copy_elements(
        isolate: Ptr<Isolate>,
        dst: Tagged<FixedArray>,
        dst_index: u32,
        src: Tagged<FixedArray>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        // DCHECK_GE(len, 0);
        // DCHECK(dst->is_in_bounds(dst_index));
        // DCHECK_LE(dst_index + len, dst->capacity().value());
        // DCHECK(src->is_in_bounds(src_index));
        // DCHECK_LE(src_index + len, src->capacity().value());
        let dst_slot = CompressedObjectSlot::from_tagged_impl(
            dst.objects_mut().cast::<TaggedMember<Object>>().offset(dst_index as isize).cast(),
        );
        let src_slot = CompressedObjectSlot::from_tagged_impl(
            src.objects_mut().cast::<TaggedMember<Object>>().offset(src_index as isize).cast(),
        );
        isolate.heap_mut().copy_range_compressed_object_slot(dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::from_tagged_impl(
            self.derived().objects().cast::<TaggedMember<Object>>().offset(index as isize).cast(),
        )
    }
}

impl TaggedArrayBase<ObjectBoilerplateDescription, Object> {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().length.p() }

    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().length.p() }

    #[inline]
    pub unsafe fn get(&self, index: u32) -> TaggedObject {
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived().objects().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_load::<TaggedObject>()
    }

    #[inline]
    pub unsafe fn set_value(&self, index: u32, value: TaggedObject, mode: WriteBarrierMode) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived_mut().objects_mut().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::from_tagged_impl(
            self.derived().objects().cast::<TaggedMember<Object>>().offset(index as isize).cast(),
        )
    }
}

impl TaggedArrayBaseProtectedFixedArray {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().length.p() }

    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().length.p() }

    #[inline]
    pub unsafe fn get(&self, index: u32) -> TaggedUnion<Union<Smi, TrustedObject>, TaggedObject> {
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived()
            .objects()
            .cast::<TaggedMember<Union<Smi, TrustedObject>, TrustedSpaceCompressionScheme>>()
            .offset(index as isize)
            .relaxed_load::<TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>>()
    }

    #[inline]
    pub unsafe fn set_value(
        &self,
        index: u32,
        value: TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived_mut()
            .objects_mut()
            .cast::<TaggedMember<Union<Smi, TrustedObject>, TrustedSpaceCompressionScheme>>()
            .offset(index as isize)
            .relaxed_store(self.derived_mut().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn set(&self, index: u32, value: TaggedSmi) {
        self.set_value(index, TaggedUnion::from_tagged_smi(value), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::from_tagged_impl(
            self.derived()
                .objects()
                .cast::<TaggedMember<Union<Smi, TrustedObject>, TrustedSpaceCompressionScheme>>()
                .offset(index as isize)
                .cast(),
        )
    }
}

impl TaggedArrayBaseProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().length.p() }

    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().length.p() }

    #[inline]
    pub unsafe fn get(&self, index: u32) -> TaggedUnionTrustedObject {
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived()
            .objects()
            .cast::<TaggedMemberTrustedObject>()
            .offset(index as isize)
            .relaxed_load::<TaggedUnionTrustedObject>()
    }

    #[inline]
    pub unsafe fn set_value(&self, index: u32, value: TaggedUnionTrustedObject, mode: WriteBarrierMode) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived_mut().objects_mut().cast::<TaggedMemberTrustedObject>().offset(index as isize).relaxed_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::from_tagged_impl(
            self.derived().objects().cast::<TaggedMemberTrustedObject>().offset(index as isize).cast(),
        )
    }
}

impl TaggedArrayBase<RegExpMatchInfo, Smi> {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().length.p() }

    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().length.p() }

    pub const DEFAULT_MODE: WriteBarrierMode = WriteBarrierMode::SKIP_WRITE_BARRIER;

    #[inline]
    pub unsafe fn get(&self, index: u32) -> TaggedSmi {
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived().objects().cast::<TaggedMember<Smi>>().offset(index as isize).relaxed_load_smi()
    }

    #[inline]
    pub unsafe fn set_value(&self, index: u32, value: TaggedSmi, mode: WriteBarrierMode) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived_mut().objects_mut().cast::<TaggedMember<Smi>>().offset(index as isize).relaxed_store_smi(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn copy_elements(
        isolate: Ptr<Isolate>,
        dst: Tagged<RegExpMatchInfo>,
        dst_index: u32,
        src: Tagged<RegExpMatchInfo>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        // DCHECK_GE(len, 0);
        // DCHECK(dst->is_in_bounds(dst_index));
        // DCHECK_LE(dst_index + len, dst->capacity().value());
        // DCHECK(src->is_in_bounds(src_index));
        // DCHECK_LE(src_index + len, src->capacity().value());
        let dst_slot = CompressedObjectSlot::from_tagged_impl(
            dst.objects_mut().cast::<TaggedMember<Smi>>().offset(dst_index as isize).cast(),
        );
        let src_slot = CompressedObjectSlot::from_tagged_impl(
            src.objects_mut().cast::<TaggedMember<Smi>>().offset(src_index as isize).cast(),
        );
        isolate.heap_mut().copy_range_compressed_object_slot(dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::from_tagged_impl(
            self.derived().objects().cast::<TaggedMember<Smi>>().offset(index as isize).cast(),
        )
    }
}

impl TaggedArrayBase<ScriptContextTable, Context, HeapObject> {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().capacity.p() }

    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().capacity.p() }

    #[inline]
    pub unsafe fn get(&self, index: u32) -> Tagged<Context> {
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived()
            .objects()
            .cast::<TaggedMember<Context>>()
            .offset(index as isize)
            .relaxed_load::<Tagged<Context>>()
    }

    #[inline]
    // DCHECK(is_in_bounds(index));
    pub unsafe fn get_with_acquire_load_tag(&self, index: u32, p2: AcquireLoadTag) -> Tagged<Context> {
        self.derived()
            .objects()
            .cast::<TaggedMember<Context>>()
            .offset(index as isize)
            .acquire_load::<Tagged<Context>>()
    }

    #[inline]
    pub unsafe fn set_value_release_store_tag(
        &self,
        index: u32,
        value: Tagged<Context>,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        self.derived_mut().objects_mut().cast::<TaggedMember<Context>>().offset(index as isize).release_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn copy_elements(
        isolate: Ptr<Isolate>,
        dst: Tagged<ScriptContextTable>,
        dst_index: u32,
        src: Tagged<ScriptContextTable>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        // DCHECK_GE(len, 0);
        // DCHECK(dst->is_in_bounds(dst_index));
        // DCHECK_LE(dst_index + len, dst->capacity().value());
        // DCHECK(src->is_in_bounds(src_index));
        // DCHECK_LE(src_index + len, src->capacity().value());
        let dst_slot = CompressedObjectSlot::from_tagged_impl(
            dst.objects_mut().cast::<TaggedMember<Context>>().offset(dst_index as isize).cast(),
        );
        let src_slot = CompressedObjectSlot::from_tagged_impl(
            src.objects_mut().cast::<TaggedMember<Context>>().offset(src_index as isize).cast(),
        );
        isolate.heap_mut().copy_range_compressed_object_slot(dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::from_tagged_impl(
            self.derived().objects().cast::<TaggedMember<Context>>().offset(index as isize).cast(),
        )
    }
}

impl TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase> {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().length.p() }

    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().length.p() }

    #[inline]
    pub unsafe fn get(&self, index: u32) -> TaggedObject {
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived().objects().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_load::<TaggedObject>()
    }

    #[inline]
    pub unsafe fn set_value(&self, index: u32, value: TaggedObject, mode: WriteBarrierMode) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived_mut().objects_mut().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn copy_elements(
        isolate: Ptr<Isolate>,
        dst: Tagged<TrustedFixedArray>,
        dst_index: u32,
        src: Tagged<TrustedFixedArray>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        // DCHECK_GE(len, 0);
        // DCHECK(dst->is_in_bounds(dst_index));
        // DCHECK_LE(dst_index + len, dst->capacity().value());
        // DCHECK(src->is_in_bounds(src_index));
        // DCHECK_LE(src_index + len, src->capacity().value());
        let dst_slot = CompressedObjectSlot::from_tagged_impl(
            dst.objects_mut().cast::<TaggedMember<Object>>().offset(dst_index as isize).cast(),
        );
        let src_slot = CompressedObjectSlot::from_tagged_impl(
            src.objects_mut().cast::<TaggedMember<Object>>().offset(src_index as isize).cast(),
        );
        isolate.heap_mut().copy_range_compressed_object_slot(dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::from_tagged_impl(
            self.derived().objects().cast::<TaggedMember<Object>>().offset(index as isize).cast(),
        )
    }
}

impl TaggedArrayBase<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase> {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().length.p() }

    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().length.p() }

    #[inline]
    pub unsafe fn get(
        &self,
        index: u32,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived()
            .objects()
            .cast::<TaggedMember<MaybeObject>>()
            .offset(index as isize)
            .relaxed_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    pub unsafe fn set_value(
        &self,
        index: u32,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived_mut().objects_mut().cast::<TaggedMember<MaybeObject>>().offset(index as isize).relaxed_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::from_tagged_impl(
            self.derived().objects().cast::<TaggedMember<MaybeObject>>().offset(index as isize).cast(),
        )
    }
}

impl TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject> {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().capacity.p() }

    #[inline]
    pub unsafe fn get(
        &self,
        index: u32,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived()
            .objects()
            .cast::<TaggedMember<MaybeObject>>()
            .offset(index as isize)
            .relaxed_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    // DCHECK(is_in_bounds(index));
    pub unsafe fn get_with_acquire_load_tag(
        &self,
        index: u32,
        p2: AcquireLoadTag,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.derived()
            .objects()
            .cast::<TaggedMember<MaybeObject>>()
            .offset(index as isize)
            .acquire_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    pub unsafe fn set_maybe_object(
        &self,
        index: u32,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        tag: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        self.derived_mut().objects_mut().cast::<TaggedMember<MaybeObject>>().offset(index as isize).relaxed_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_value_release_store_tag(
        &self,
        index: u32,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        self.derived_mut().objects_mut().cast::<TaggedMember<MaybeObject>>().offset(index as isize).release_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn copy_elements(
        isolate: Ptr<Isolate>,
        dst: Tagged<WeakArrayList>,
        dst_index: u32,
        src: Tagged<WeakArrayList>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        // DCHECK_GE(len, 0);
        // DCHECK(dst->is_in_bounds(dst_index));
        // DCHECK_LE(dst_index + len, dst->capacity().value());
        // DCHECK(src->is_in_bounds(src_index));
        // DCHECK_LE(src_index + len, src->capacity().value());
        let dst_slot = CompressedMaybeObjectSlot::from_tagged_impl(
            dst.objects_mut().cast::<TaggedMember<MaybeObject>>().offset(dst_index as isize).cast(),
        );
        let src_slot = CompressedMaybeObjectSlot::from_tagged_impl(
            src.objects_mut().cast::<TaggedMember<MaybeObject>>().offset(src_index as isize).cast(),
        );
        isolate.heap_mut().copy_range_compressed_maybe_object_slot(dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::from_tagged_impl(
            self.derived().objects().cast::<TaggedMember<MaybeObject>>().offset(index as isize).cast(),
        )
    }
}

impl TaggedArrayBase<WeakFixedArray, MaybeObject> {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().length.p() }

    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().length.p() }

    #[inline]
    pub unsafe fn get(
        &self,
        index: u32,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived()
            .objects()
            .cast::<TaggedMember<MaybeObject>>()
            .offset(index as isize)
            .relaxed_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    // DCHECK(is_in_bounds(index));
    pub unsafe fn get_with_acquire_load_tag(
        &self,
        index: u32,
        p2: AcquireLoadTag,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.derived()
            .objects()
            .cast::<TaggedMember<MaybeObject>>()
            .offset(index as isize)
            .acquire_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    pub unsafe fn set_value(
        &self,
        index: u32,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived_mut().objects_mut().cast::<TaggedMember<MaybeObject>>().offset(index as isize).relaxed_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_value_release_store_tag(
        &self,
        index: u32,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        self.derived_mut().objects_mut().cast::<TaggedMember<MaybeObject>>().offset(index as isize).release_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn copy_elements(
        isolate: Ptr<Isolate>,
        dst: Tagged<WeakFixedArray>,
        dst_index: u32,
        src: Tagged<WeakFixedArray>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        // DCHECK_GE(len, 0);
        // DCHECK(dst->is_in_bounds(dst_index));
        // DCHECK_LE(dst_index + len, dst->capacity().value());
        // DCHECK(src->is_in_bounds(src_index));
        // DCHECK_LE(src_index + len, src->capacity().value());
        let dst_slot = CompressedMaybeObjectSlot::from_tagged_impl(
            dst.objects_mut().cast::<TaggedMember<MaybeObject>>().offset(dst_index as isize).cast(),
        );
        let src_slot = CompressedMaybeObjectSlot::from_tagged_impl(
            src.objects_mut().cast::<TaggedMember<MaybeObject>>().offset(src_index as isize).cast(),
        );
        isolate.heap_mut().copy_range_compressed_maybe_object_slot(dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::from_tagged_impl(
            self.derived().objects().cast::<TaggedMember<MaybeObject>>().offset(index as isize).cast(),
        )
    }
}

impl TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject> {
    #[inline]
    pub unsafe fn capacity_field_mut(&self) -> Ptr<u32> { self.derived_mut().length.p() }

    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().length.p() }

    #[inline]
    pub unsafe fn set_value(
        &self,
        index: u32,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(!is_cow_array());
        // DCHECK(is_in_bounds(index));
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        self.derived_mut().objects_mut().cast::<TaggedMember<MaybeObject>>().offset(index as isize).relaxed_store(
            self.derived_mut().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::from_tagged_impl(
            self.derived().objects().cast::<TaggedMember<MaybeObject>>().offset(index as isize).cast(),
        )
    }
}

impl TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>> {
    #[inline]
    pub unsafe fn capacity_field(&self) -> Ptr<u32> { self.derived().length.p() }
}

pub const DEFAULT_MODE: WriteBarrierMode = WriteBarrierMode::UPDATE_WRITE_BARRIER;

pub const ELEMENT_SIZE: i32 = TAGGED_SIZE;

/// Maximal allowed capacity, in number of elements. Chosen s.t. the byte size
/// fits into a Smi which is necessary for being able to create a free space
/// filler.
pub const MAX_CAPACITY: u32 = MAX_FIXED_ARRAY_CAPACITY;

rt::forward!(TaggedArrayBase<ArrayList, Object, HeapObject> as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell> as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBase<FixedArray, Object> as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBase<ObjectBoilerplateDescription, Object> as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBaseProtectedFixedArray as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBaseProtectedWeakFixedArray as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBase<RegExpMatchInfo, Smi> as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBase<ScriptContextTable, Context, HeapObject> as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase> as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBase<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase> as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject> as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBase<WeakFixedArray, MaybeObject> as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject> as CapacityField: capacity_field(&self) -> Ptr<u32> = Self::capacity_field_mut);
rt::forward!(TaggedArrayBase<ArrayList, Object, HeapObject> as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);
rt::forward!(TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell> as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);
rt::forward!(TaggedArrayBase<FixedArray, Object> as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);
rt::forward!(TaggedArrayBase<ObjectBoilerplateDescription, Object> as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);
rt::forward!(TaggedArrayBaseProtectedFixedArray as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);
rt::forward!(TaggedArrayBaseProtectedWeakFixedArray as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);
rt::forward!(TaggedArrayBase<RegExpMatchInfo, Smi> as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);
rt::forward!(TaggedArrayBase<ScriptContextTable, Context, HeapObject> as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);
rt::forward!(TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>> as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);
rt::forward!(TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase> as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);
rt::forward!(TaggedArrayBase<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase> as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);
rt::forward!(TaggedArrayBase<WeakFixedArray, MaybeObject> as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);
rt::forward!(TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject> as CapacityField_2: capacity_field(&self) -> Ptr<u32> = Self::capacity_field);

pub trait CapacityField_2: Sized {
    unsafe fn capacity_field(&self) -> Ptr<u32>;
}

pub trait CapacityField: Sized {
    unsafe fn capacity_field(&self) -> Ptr<u32>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray {
    pub base: TaggedArrayBase<FixedArray, Object>,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

rt::derives!(FixedArray, base: TaggedArrayBase<FixedArray, Object>);

impl FixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::FixedArrayMap;

    pub const MAX_LENGTH: u32 = MAX_CAPACITY;

    pub const MAX_REGULAR_LENGTH: i32 = ((MAX_REGULAR_HEAP_OBJECT_SIZE as usize
        - (size_of::<HeapObject>() + UINT32_SIZE as usize))
        / TAGGED_SIZE as usize) as i32;

    #[inline]
    pub unsafe fn offset_of_data_start_ephemeron_hash_table() -> i32 {
        offset_of!(EphemeronHashTable, base.base.base.base.flexible_array_member_data) as i32
    }

    #[inline]
    pub unsafe fn offset_of_data_start_fixed_array() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(FixedArray as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start_fixed_array);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedArray {
    pub base: TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

rt::derives!(TrustedFixedArray, base: TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>);

impl TrustedFixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::TrustedFixedArrayMap;

    pub const MAX_LENGTH: u32 = MAX_CAPACITY;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(TrustedFixedArray as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedFixedArray {
    pub base: TaggedArrayBaseProtectedFixedArray,
    pub flexible_array_member_data: [TaggedMember<Union<Smi, TrustedObject>, TrustedSpaceCompressionScheme>; 0],
}

rt::derives!(ProtectedFixedArray, base: TaggedArrayBaseProtectedFixedArray);

impl ProtectedFixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::ProtectedFixedArrayMap;

    pub const MAX_LENGTH: u32 = MAX_CAPACITY;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<Union<Smi, TrustedObject>, TrustedSpaceCompressionScheme>; 0]> {
        self.flexible_array_member_data.p()
    }

    #[inline]
    pub unsafe fn objects_mut(
        &self,
    ) -> Ptr<[TaggedMember<Union<Smi, TrustedObject>, TrustedSpaceCompressionScheme>; 0]> {
        self.flexible_array_member_data.p()
    }
}

rt::forward!(ProtectedFixedArray as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayExact {
    pub base: FixedArray,
}

rt::derives!(FixedArrayExact, base: FixedArray);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakFixedArray {
    pub base: TaggedArrayBase<WeakFixedArray, MaybeObject>,
    pub flexible_array_member_data: [TaggedMember<MaybeObject>; 0],
}

rt::derives!(WeakFixedArray, base: TaggedArrayBase<WeakFixedArray, MaybeObject>);

impl WeakFixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::WeakFixedArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start_weak_fixed_array() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<MaybeObject>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMember<MaybeObject>; 0]> { self.flexible_array_member_data.p() }
}

#[cfg(feature = "builtins")]
rt::forward!(WeakFixedArray as OffsetOfDataStart_2<TransitionArray>: offset_of_data_start() -> i32 = Self::offset_of_data_start_transition_array);
rt::forward!(WeakFixedArray as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start_weak_fixed_array);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakHomomorphicFixedArray {
    pub base: TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject>,
    pub flexible_array_member_data: [TaggedMember<MaybeObject>; 0],
}

rt::derives!(WeakHomomorphicFixedArray, base: TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject>);

impl WeakHomomorphicFixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::WeakHomomorphicFixedArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMember<MaybeObject>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<MaybeObject>; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(WeakHomomorphicFixedArray as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedWeakFixedArray {
    pub base: TaggedArrayBase<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>,
    pub flexible_array_member_data: [TaggedMember<MaybeObject>; 0],
}

rt::derives!(TrustedWeakFixedArray, base: TaggedArrayBase<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>);

impl TrustedWeakFixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::TrustedWeakFixedArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMember<MaybeObject>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<MaybeObject>; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(TrustedWeakFixedArray as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedWeakFixedArray {
    pub base: TaggedArrayBaseProtectedWeakFixedArray,
    pub flexible_array_member_data: [TaggedMemberTrustedObject; 0],
}

rt::derives!(ProtectedWeakFixedArray, base: TaggedArrayBaseProtectedWeakFixedArray);

impl ProtectedWeakFixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::ProtectedWeakFixedArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMemberTrustedObject; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMemberTrustedObject; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(ProtectedWeakFixedArray as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayList {
    pub base: TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
    pub capacity: u32,
    pub length: u32,
    pub flexible_array_member_data: [TaggedMember<MaybeObject>; 0],
}

rt::derives!(WeakArrayList, base: TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>);

impl WeakArrayList {
    #[inline]
    pub unsafe fn capacity_for_length(length: u32) -> u32 { length.wrapping_add((length / 2).max(2)) }

    /// Maximal allowed length, in number of elements. Chosen s.t. the byte size
    /// fits into a Smi which is necessary for being able to create a free space
    /// filler.
    /// TODO(jgruber): The kMaxLength could be larger (`(Smi::MAX_VALUE -
    /// sizeof(Header)) / ELEMENT_SIZE`), but our tests rely on a
    /// smaller maximum to avoid timeouts.
    pub const MAX_CAPACITY: u32 = MAX_FIXED_ARRAY_CAPACITY;

    pub const CAPACITY_OFFSET: u32 = size_of::<HeapObject>() as u32;

    pub const LENGTH_OFFSET: u32 = Self::CAPACITY_OFFSET + UINT32_SIZE as u32;

    pub const HEADER_SIZE: u32 = Self::LENGTH_OFFSET + UINT32_SIZE as u32;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<MaybeObject>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMember<MaybeObject>; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(WeakArrayList as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

impl WeakArrayList {
    #[inline]
    pub unsafe fn size_for_capacity(capacity: u32) -> i32 {
        TaggedArrayBase::<Self, MaybeObject, HeapObject>::size_for(capacity as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListIterator {
    pub index: u32,
    pub array: Tagged<WeakArrayList>,
}

impl WeakArrayListIterator {
    #[inline]
    pub unsafe fn new(array: Tagged<WeakArrayList>) -> Self { Self { index: 0, array } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayList {
    pub base: TaggedArrayBase<ArrayList, Object, HeapObject>,
    pub capacity: u32,
    pub length: u32,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

rt::derives!(ArrayList, base: TaggedArrayBase<ArrayList, Object, HeapObject>);

impl ArrayList {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::ArrayListMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(ArrayList as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);
rt::forward!(TaggedArrayBase<FixedArray, Object> as Get: get(&self, index: u32) -> TaggedObject = Self::get);
rt::forward!(TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase> as Get: get(&self, index: u32) -> TaggedObject = Self::get);
rt::forward!(TaggedArrayBase<ArrayList, Object, HeapObject> as compiler::Set: set(&self, index: u32, value: TaggedObject, mode: WriteBarrierMode) = Self::set_value);
rt::forward!(TaggedArrayBase<FixedArray, Object> as compiler::Set: set(&self, index: u32, value: TaggedObject, mode: WriteBarrierMode) = Self::set_value);
rt::forward!(TaggedArrayBaseProtectedWeakFixedArray as Set<TrustedObject>: set(&self, index: u32, value: TaggedUnionTrustedObject, mode: WriteBarrierMode) = Self::set_value);
rt::forward!(TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase> as compiler::Set: set(&self, index: u32, value: TaggedObject, mode: WriteBarrierMode) = Self::set_value);
rt::forward!(TaggedArrayBase<WeakFixedArray, MaybeObject> as Set<HeapObject>: set(&self, index: u32, value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, mode: WriteBarrierMode) = Self::set_value);

pub trait Set<T>: Sized {
    unsafe fn set(
        &self,
        index: u32,
        value: TaggedUnion<Union3<Smi, T, Weak<T>>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    );
}

impl<Derived: Copy, Super: Copy> TaggedArrayBase<Derived, Object, Super> {
    #[inline]
    pub unsafe fn set(&self, index: u32, value: TaggedSmi)
    where
        Self: compiler::Set,
    {
        <Self as compiler::Set>::set(
            self,
            index,
            TaggedObject::from_tagged_impl(value.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    /// Right-trim the array.
    /// Invariant: 0 < new_length <= length()
    #[inline]
    pub unsafe fn right_trim(&self, isolate: Ptr<Isolate>, new_capacity: u32)
    where
        Self: CapacityField_2 + CapacityField,
        Derived: OffsetOfDataStart,
    {
        let old_capacity = *Ptr::to(&mut self.capacity()).value_move();
        // Due to possible canonicalization.
        let _cmp = cmp_gt_impl_lhs(new_capacity, 0);
        rt::check!(_cmp, v8_fatal, c"new_capacity > 0");
        check_le!(new_capacity, old_capacity, c"new_capacity <= old_capacity");
        if new_capacity == old_capacity {
            return;
        }
        isolate.heap_mut().right_trim_array::<Derived, Derived, Object, Super>(
            cast_ptr::<Derived, _, Tagged<TaggedArrayBase<Derived, Object, Super>>>(
                self.p(),
                SourceLocation::current_if_debug(),
            ),
            new_capacity,
            old_capacity,
        );
    }
}

impl<Derived: Copy, T: Copy, Super: Copy> TaggedArrayBase<Derived, Union3<Smi, T, Weak<T>>, Super> {
    #[inline]
    pub unsafe fn set(&self, index: u32, value: TaggedSmi)
    where
        Self: Set<T>,
    {
        <Self as Set<T>>::set(self, index, TaggedUnion::<Union3<Smi, T, Weak<T>>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(value), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn raw_field_of_first_element_2(&self) -> CompressedMaybeObjectSlot
    where
        Self: RawFieldOfElementAt_2,
    {
        <Self as RawFieldOfElementAt_2>::raw_field_of_element_at(self, 0)
    }
}

rt::forward!(TaggedArrayBase<FixedArray, Object> as CopyElements<FixedArray>: copy_elements(isolate: Ptr<Isolate>, dst: Tagged<FixedArray>, dst_index: u32, src: Tagged<FixedArray>, src_index: u32, len: u32, mode: WriteBarrierMode) = Self::copy_elements);
rt::forward!(TaggedArrayBase<WeakFixedArray, MaybeObject> as CopyElements<WeakFixedArray>: copy_elements(isolate: Ptr<Isolate>, dst: Tagged<WeakFixedArray>, dst_index: u32, src: Tagged<WeakFixedArray>, src_index: u32, len: u32, mode: WriteBarrierMode) = Self::copy_elements);

pub trait RawFieldOfElementAt: Sized {
    unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot;
}

pub trait RawFieldOfElementAt_2: Sized {
    unsafe fn raw_field_of_element_at(&self, index: u32) -> CompressedMaybeObjectSlot;
}

rt::forward!(TaggedArrayBase<ArrayList, Object, HeapObject> as RawFieldOfElementAt: raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot = Self::raw_field_of_element_at);
rt::forward!(TaggedArrayBase<FixedArray, Object> as RawFieldOfElementAt: raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot = Self::raw_field_of_element_at);
rt::forward!(TaggedArrayBase<ObjectBoilerplateDescription, Object> as RawFieldOfElementAt: raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot = Self::raw_field_of_element_at);
rt::forward!(TaggedArrayBaseProtectedFixedArray as RawFieldOfElementAt: raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot = Self::raw_field_of_element_at);
rt::forward!(TaggedArrayBaseProtectedWeakFixedArray as RawFieldOfElementAt_2: raw_field_of_element_at(&self, index: u32) -> CompressedMaybeObjectSlot = Self::raw_field_of_element_at);
rt::forward!(TaggedArrayBase<RegExpMatchInfo, Smi> as RawFieldOfElementAt: raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot = Self::raw_field_of_element_at);
rt::forward!(TaggedArrayBase<ScriptContextTable, Context, HeapObject> as RawFieldOfElementAt: raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot = Self::raw_field_of_element_at);
rt::forward!(TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase> as RawFieldOfElementAt: raw_field_of_element_at(&self, index: u32) -> CompressedObjectSlot = Self::raw_field_of_element_at);
rt::forward!(TaggedArrayBase<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase> as RawFieldOfElementAt_2: raw_field_of_element_at(&self, index: u32) -> CompressedMaybeObjectSlot = Self::raw_field_of_element_at);
rt::forward!(TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject> as RawFieldOfElementAt_2: raw_field_of_element_at(&self, index: u32) -> CompressedMaybeObjectSlot = Self::raw_field_of_element_at);
rt::forward!(TaggedArrayBase<WeakFixedArray, MaybeObject> as RawFieldOfElementAt_2: raw_field_of_element_at(&self, index: u32) -> CompressedMaybeObjectSlot = Self::raw_field_of_element_at);
rt::forward!(TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject> as RawFieldOfElementAt_2: raw_field_of_element_at(&self, index: u32) -> CompressedMaybeObjectSlot = Self::raw_field_of_element_at);

impl FixedArray {
    #[inline]
    pub unsafe fn make_isolate(
        isolate: Ptr<Isolate>,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_2<Self> {
        if length > FixedArrayBase::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".p(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_2::from_handle_read_only(isolate.roots_table().empty_fixed_array());
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result = cast::<Self, Self, _, Handle_2<Self>>(<TaggedArrayBase<Self, Object>>::allocate::<
            { Self::MAP_ROOT_INDEX as u16 },
        >(isolate, length, no_gc.p(), allocation, hint));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        memset_tagged_slot_base(
            result.deref().raw_field_of_first_element().base,
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            length as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn make_local_isolate(
        isolate: Ptr<LocalIsolate>,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_2<Self> {
        if length > FixedArrayBase::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".p(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_2::from_handle_read_only(isolate.roots_table().empty_fixed_array());
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result = cast::<Self, Self, _, Handle_2<Self>>(<TaggedArrayBase<Self, Object>>::allocate_local_isolate::<
            { Self::MAP_ROOT_INDEX as u16 },
        >(isolate, length, no_gc.p(), allocation, hint));
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        memset_tagged_slot_base(
            result.deref().raw_field_of_first_element().base,
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            length as usize,
        );
        result
    }
}

impl TrustedFixedArray {
    #[inline]
    pub unsafe fn make<IsolateT: Copy>(
        isolate: Ptr<IsolateT>,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle_2<Self>
    where
        TaggedArrayBase<Self, Object, TrustedFixedArrayBase>: Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>,
    {
        // DCHECK(allocation == AllocationType::Trusted || allocation == AllocationType::SharedTrusted);
        if capacity > Self::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".p(),
                rt::va!(capacity),
            );
        }
        // TODO(saelo): once we have trusted read-only roots, we can return the
        // empty_trusted_fixed_array here. Currently this isn't possible because the
        // (mutable) empty_trusted_fixed_array will be created via this function.
        // The same is true for the other trusted-space arrays below.

        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result =
            trusted_cast::<Self, Self, _, Handle_2<Self>>(
                <TaggedArrayBase<Self, Object, TrustedFixedArrayBase> as Allocate<
                    IsolateT,
                    Self,
                    { Self::MAP_ROOT_INDEX as u16 },
                >>::allocate(isolate, capacity, no_gc.p(), allocation, AllocationHint::new()),
            );
        memset_tagged_slot_base(
            result.deref().raw_field_of_first_element().base,
            TaggedUnion::from_tagged_smi(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

pub trait Allocate<IsolateT, Derived, const N: u16>: Sized {
    unsafe fn allocate(
        isolate: Ptr<IsolateT>,
        capacity: u32,
        no_gc_out: Ptr<optional_3<DisallowGarbageCollection>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_2<Derived>;
}

impl ProtectedFixedArray {
    /// Allocate a new ProtectedFixedArray of the given capacity, initialized with
    /// Smi::zero().
    #[inline]
    pub unsafe fn make<IsolateT: Copy>(isolate: Ptr<IsolateT>, capacity: u32) -> Handle_2<Self>
    where
        TaggedArrayBaseProtectedFixedArray: Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>,
    {
        if capacity > Self::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".p(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result = trusted_cast::<Self, Self, _, Handle_2<Self>>(<TaggedArrayBaseProtectedFixedArray as Allocate<
            IsolateT,
            Self,
            { Self::MAP_ROOT_INDEX as u16 },
        >>::allocate(
            isolate,
            capacity,
            no_gc.p(),
            AllocationType::Trusted,
            AllocationHint::new(),
        ));
        memset_tagged_slot_base(
            result.deref().raw_field_of_first_element().base,
            TaggedUnion::from_tagged_smi(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl<Derived: Copy, ElementT_: Copy, Super: Copy, const N: u16> Allocate<Isolate, Derived, N>
    for TaggedArrayBase<Derived, ElementT_, Super>
where
    Derived: OffsetOfDataStart,
    Self: CapacityField,
{
    #[inline(always)]
    unsafe fn allocate(
        isolate: Ptr<Isolate>,
        capacity: u32,
        no_gc_out: Ptr<optional_3<DisallowGarbageCollection>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_2<Derived> {
        TaggedArrayBase::<Derived, ElementT_, Super>::allocate::<N>(isolate, capacity, no_gc_out, allocation, hint)
    }
}

impl<Derived: Copy, ElementT_: Copy, Super: Copy, const N: u16> Allocate<LocalIsolate, Derived, N>
    for TaggedArrayBase<Derived, ElementT_, Super>
where
    Derived: OffsetOfDataStart,
    Self: CapacityField,
{
    #[inline(always)]
    unsafe fn allocate(
        isolate: Ptr<LocalIsolate>,
        capacity: u32,
        no_gc_out: Ptr<optional_3<DisallowGarbageCollection>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_2<Derived> {
        TaggedArrayBase::<Derived, ElementT_, Super>::allocate_local_isolate::<N>(
            isolate, capacity, no_gc_out, allocation, hint,
        )
    }
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn capacity(&self) -> SafeHeapObjectSize { SafeHeapObjectSize::from_copy(self.capacity) }

    #[inline]
    pub unsafe fn capacity_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::new(AsAtomic32::relaxed_load(self.capacity.p()))
    }

    /// The function returns an alias instead of uint32_t to incrementally convert
    /// callsites without missing any implicit casts.
    #[inline]
    pub unsafe fn length(&self) -> SafeHeapObjectSize { SafeHeapObjectSize::from_copy(self.length) }

    #[inline]
    pub unsafe fn ulength(&self) -> SafeHeapObjectSize { self.length() }

    #[inline]
    pub unsafe fn set_length(&self, value: u32) { self.m().length = value; }
}

impl FixedArray {
    /// For compatibility with FixedDoubleArray:
    /// TODO(jgruber): Only needed for FixedArrays used as JSObject elements.
    #[inline]
    pub unsafe fn is_the_hole(&self, isolate: Ptr<Isolate>, index: u32) -> bool { is_the_hole_object(self.get(index)) }

    #[inline]
    pub unsafe fn set_the_hole(&self, isolate: Ptr<Isolate>, index: u32) {
        self.set_the_hole_read_only_roots(ReadOnlyRoots::from_isolate(isolate), index);
    }

    #[inline]
    pub unsafe fn set_the_hole_read_only_roots(&self, ro_roots: ReadOnlyRoots, index: u32) {
        self.set_value(
            index,
            TaggedObject::from_tagged_impl(ro_roots.the_hole_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    /// TODO(jgruber): Only needed for FixedArrays used as JSObject elements.
    #[inline]
    pub unsafe fn fill_with_holes(&self, from: u32, to: u32) {
        let roots = get_read_only_roots();
        for i in from..to {
            self.set_value(
                i,
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
    }

    /// TODO(jgruber): Only needed for FixedArrays used as JSObject elements.
    #[inline]
    pub unsafe fn move_elements(
        &self,
        isolate: Ptr<Isolate>,
        dst_index: u32,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        <TaggedArrayBase<Self, Object>>::move_elements(
            isolate,
            Tagged::from_ptr(self.p()),
            dst_index,
            Tagged::from_ptr(self.p()),
            src_index,
            len,
            mode,
        );
    }

    #[inline]
    pub unsafe fn copy_elements(
        &self,
        isolate: Ptr<Isolate>,
        dst_index: u32,
        src: Tagged<Self>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        <TaggedArrayBase<Self, Object>>::copy_elements(
            isolate,
            Tagged::from_ptr(self.p()),
            dst_index,
            src,
            src_index,
            len,
            mode,
        );
    }

    #[inline]
    pub unsafe fn resize(
        isolate: Ptr<Isolate>,
        xs: DirectHandle<Self>,
        new_capacity: u32,
        allocation: AllocationType,
        mode: WriteBarrierMode,
    ) -> Handle_2<Self> {
        let ys = Self::make_isolate(isolate, new_capacity, allocation, AllocationHint::new());
        let elements_to_copy = new_capacity.min(*Ptr::to(&mut xs.capacity()).value_move());
        <TaggedArrayBase<Self, Object>>::copy_elements(isolate, ys.deref(), 0, xs.deref(), 0, elements_to_copy, mode);
        ys
    }
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn allocated_size(&self) -> i32 {
        // TODO(375937549): Convert to uint32_t.
        TaggedArrayBase::<Self, MaybeObject, HeapObject>::size_for(
            *Ptr::to(&mut self.capacity_with_relaxed_load_tag(RELAXED_LOAD)).value_move() as i32,
        )
    }
}

impl WeakFixedArray {
    #[inline]
    pub unsafe fn make_isolate(
        isolate: Ptr<Isolate>,
        capacity: u32,
        allocation: AllocationType,
        initial_value: MaybeDirectHandle<Object>,
    ) -> Handle_2<Self> {
        check_le!(capacity, c"capacity <= kMaxCapacity");
        if capacity == 0 {
            return Handle_2::from_handle_read_only(isolate.roots_table().empty_weak_fixed_array());
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result =
            cast::<Self, Self, _, Handle_2<Self>>(<TaggedArrayBase<Self, MaybeObject>>::allocate::<
                { Self::MAP_ROOT_INDEX as u16 },
            >(
                isolate, capacity, no_gc.p(), allocation, AllocationHint::new()
            ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        memset_tagged_slot_base(
            result.deref().raw_field_of_first_element_2().base,
            TaggedUnion::from_tagged_object(if initial_value.is_null() {
                TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base)
            } else {
                initial_value.to_handle_checked_2().deref_object()
            }),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn make_local_isolate(
        isolate: Ptr<LocalIsolate>,
        capacity: u32,
        allocation: AllocationType,
        initial_value: MaybeDirectHandle<Object>,
    ) -> Handle_2<Self> {
        check_le!(capacity, c"capacity <= kMaxCapacity");
        if capacity == 0 {
            return Handle_2::from_handle_read_only(isolate.roots_table().empty_weak_fixed_array());
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result =
            cast::<Self, Self, _, Handle_2<Self>>(<TaggedArrayBase<Self, MaybeObject>>::allocate_local_isolate::<
                { Self::MAP_ROOT_INDEX as u16 },
            >(
                isolate, capacity, no_gc.p(), allocation, AllocationHint::new()
            ));
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        memset_tagged_slot_base(
            result.deref().raw_field_of_first_element_2().base,
            TaggedUnion::from_tagged_object(if initial_value.is_null() {
                TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base)
            } else {
                initial_value.to_handle_checked_2().deref_object()
            }),
            capacity as usize,
        );
        result
    }
}

impl WeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        capacity: u32,
        allocation: AllocationType,
        initial_value: MaybeDirectHandle<Object>,
    ) -> Handle_2<Self> {
        check_le!(capacity, c"capacity <= kMaxCapacity");
        // DCHECK_NE(capacity, 0);
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result =
            cast::<Self, Self, _, Handle_2<Self>>(<TaggedArrayBase<Self, MaybeObject>>::allocate::<
                { Self::MAP_ROOT_INDEX as u16 },
            >(
                isolate, capacity, no_gc.p(), allocation, AllocationHint::new()
            ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        memset_tagged_slot_base(
            result.deref().raw_field_of_first_element_2().base,
            TaggedUnion::from_tagged_object(if initial_value.is_null() {
                TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base)
            } else {
                initial_value.to_handle_checked_2().deref_object()
            }),
            capacity as usize,
        );
        result
    }
}

impl TrustedWeakFixedArray {
    #[inline]
    pub unsafe fn make<IsolateT: Copy>(isolate: Ptr<IsolateT>, capacity: u32) -> Handle_2<Self>
    where
        TaggedArrayBase<Self, MaybeObject, TrustedFixedArrayBase>:
            Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>,
    {
        if capacity > TrustedFixedArray::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".p(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result =
            trusted_cast::<Self, Self, _, Handle_2<Self>>(
                <TaggedArrayBase<Self, MaybeObject, TrustedFixedArrayBase> as Allocate<
                    IsolateT,
                    Self,
                    { Self::MAP_ROOT_INDEX as u16 },
                >>::allocate(
                    isolate, capacity, no_gc.p(), AllocationType::Trusted, AllocationHint::new()
                ),
            );
        memset_tagged_slot_base(
            result.deref().raw_field_of_first_element_2().base,
            TaggedUnion::from_tagged_smi(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl ProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn make<IsolateT: Copy>(isolate: Ptr<IsolateT>, capacity: u32) -> Handle_2<Self>
    where
        TaggedArrayBaseProtectedWeakFixedArray: Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>,
    {
        if capacity > TrustedFixedArray::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".p(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result =
            trusted_cast::<Self, Self, _, Handle_2<Self>>(<TaggedArrayBaseProtectedWeakFixedArray as Allocate<
                IsolateT,
                Self,
                { Self::MAP_ROOT_INDEX as u16 },
            >>::allocate(
                isolate,
                capacity,
                no_gc.p(),
                AllocationType::Trusted,
                AllocationHint::new(),
            ));
        memset_tagged_slot_base(
            result.deref().raw_field_of_first_element_2().base,
            TaggedUnion::from_tagged_smi(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn get(
        &self,
        index: u32,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        TaggedArrayBase::<Self, MaybeObject, HeapObject>::get(self, index)
    }

    /// Set the element at index to obj. The underlying array must be large enough.
    /// If you need to grow the WeakArrayList, use the static add_to_end() method
    /// instead.
    #[inline]
    pub unsafe fn set_maybe_object(
        &self,
        index: u32,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        TaggedArrayBase::<Self, MaybeObject, HeapObject>::set_maybe_object(self, index, value, RELAXED_STORE, mode);
    }

    #[inline]
    pub unsafe fn set(&self, index: u32, value: TaggedSmi) {
        self.set_maybe_object(index, TaggedUnion::from_tagged_smi(value), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn copy_elements(
        &self,
        isolate: Ptr<Isolate>,
        dst_index: u32,
        src: Tagged<Self>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        TaggedArrayBase::<Self, MaybeObject, HeapObject>::copy_elements(
            isolate,
            Tagged::from_ptr(self.p()),
            dst_index,
            src,
            src_index,
            len,
            mode,
        );
    }
}

impl WeakArrayListIterator {
    #[inline]
    pub unsafe fn next(&self) -> TaggedHeapObject {
        if !self.array.base.is_null() {
            let array_len = *Ptr::to(&mut self.array.length()).value_move();
            while self.index < array_len {
                let item = self.array.get({
                    let v = self.index;
                    self.m().index = v.wrapping_add(1);
                    v
                });
                rt::dcheck!(item.base.is_weak_or_cleared_weak());
                if !item.is_cleared_weak() {
                    return item.get_heap_object_assume_weak_weak();
                }
            }
            self.m().array = <Tagged<WeakArrayList>>::new();
        }
        TaggedHeapObject::new()
    }
}

impl ArrayList {
    #[inline]
    // DCHECK_LE(length, MAX_INT);
    pub unsafe fn length(&self) -> i32 { self.length as i32 }

    /// The function returns an alias instead of uint32_t to force conversion at
    /// the callsites without missing any implicit casts.
    #[inline]
    pub unsafe fn ulength(&self) -> SafeHeapObjectSize { SafeHeapObjectSize::new(self.length() as u32) }

    #[inline]
    pub unsafe fn set_length(&self, value: u32) { self.m().length = value; }

    #[inline]
    pub unsafe fn make_isolate(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> DirectHandle<Self> {
        if capacity == 0 {
            return DirectHandle::from_handle_read_only(isolate.roots_table().empty_array_list());
        }
        // DCHECK_LE(capacity, kMaxCapacity);
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result = <DirectHandle<Self>>::from_handle(cast::<Self, Self, _, Handle_2<Self>>(TaggedArrayBase::<
            Self,
            Object,
            HeapObject,
        >::allocate::<
            { Self::MAP_ROOT_INDEX as u16 },
        >(
            isolate,
            capacity,
            no_gc.p(),
            allocation,
            AllocationHint::new(),
        )));
        result.set_length(0);
        let roots = ReadOnlyRoots::from_isolate(isolate);
        memset_tagged_slot_base(
            result.raw_field_of_first_element().base,
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn make_local_isolate(
        isolate: Ptr<LocalIsolate>,
        capacity: u32,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        if capacity == 0 {
            return DirectHandle::from_handle_read_only(isolate.roots_table().empty_array_list());
        }
        // DCHECK_LE(capacity, kMaxCapacity);
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result = <DirectHandle<Self>>::from_handle(cast::<Self, Self, _, Handle_2<Self>>(TaggedArrayBase::<
            Self,
            Object,
            HeapObject,
        >::allocate_local_isolate::<
            { Self::MAP_ROOT_INDEX as u16 },
        >(
            isolate,
            capacity,
            no_gc.p(),
            allocation,
            AllocationHint::new(),
        )));
        result.set_length(0);
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        memset_tagged_slot_base(
            result.raw_field_of_first_element().base,
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            capacity as usize,
        );
        result
    }
}

rt::forward!(ArrayList as MakeWithIsolate<Isolate>: make(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> DirectHandle<ArrayList> = Self::make_isolate);
rt::forward!(ArrayList as MakeWithIsolate<LocalIsolate>: make(isolate: Ptr<LocalIsolate>, capacity: u32, allocation: AllocationType) -> DirectHandle<ArrayList> = Self::make_local_isolate);

impl FixedArray {
    pub unsafe fn grow_direct_handle(
        isolate: Ptr<Isolate>,
        mut array: DirectHandle<Self>,
        index: u32,
    ) -> DirectHandle<Self> {
        let len = *Ptr::to(&mut array.ulength()).value_move();
        if index >= len {
            let new_capacity = <TaggedArrayBase<Self, Object>>::new_capacity_for_index(index, len);
            array = <DirectHandle<Self>>::from_handle(cast::<Self, Self, _, Handle_2<Self>>(Self::resize(
                isolate,
                array,
                new_capacity,
                AllocationType::Young,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            )));
            // TODO(jgruber): This is somewhat subtle - other FixedArray methods
            // use `undefined` as a filler. Make this more explicit.
            array.fill_with_holes(len, new_capacity);
        }
        array
    }

    pub unsafe fn grow_handle(isolate: Ptr<Isolate>, mut array: Handle_2<Self>, index: u32) -> Handle_2<Self> {
        let len = *Ptr::to(&mut array.ulength()).value_move();
        if index >= len {
            let new_capacity = <TaggedArrayBase<Self, Object>>::new_capacity_for_index(index, len);
            array = cast::<Self, Self, _, Handle_2<Self>>(Self::resize(
                isolate,
                DirectHandle::from_handle(array),
                new_capacity,
                AllocationType::Young,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            ));
            // TODO(jgruber): This is somewhat subtle - other FixedArray methods
            // use `undefined` as a filler. Make this more explicit.
            array.fill_with_holes(len, new_capacity);
        }
        array
    }

    /// Return a grown copy if the index is bigger than the array's length.
    pub unsafe fn set_and_grow_direct_handle(
        isolate: Ptr<Isolate>,
        mut array: DirectHandle<Self>,
        index: u32,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<Self> {
        array = Self::grow_direct_handle(isolate, array, index);
        array.set_value(index, value.deref_object(), DEFAULT_MODE);
        array
    }

    pub unsafe fn set_and_grow_handle(
        isolate: Ptr<Isolate>,
        mut array: Handle_2<Self>,
        index: u32,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<Self> {
        array = Self::grow_handle(isolate, array, index);
        array.set_value(index, value.deref_object(), DEFAULT_MODE);
        array
    }

    pub unsafe fn set_and_grow_smi_direct_handle(
        isolate: Ptr<Isolate>,
        mut array: DirectHandle<Self>,
        index: u32,
        value: TaggedSmi,
    ) -> DirectHandle<Self> {
        array = Self::grow_direct_handle(isolate, array, index);
        array.set(index, value);
        array
    }

    pub unsafe fn set_and_grow_smi_handle(
        isolate: Ptr<Isolate>,
        mut array: Handle_2<Self>,
        index: u32,
        value: TaggedSmi,
    ) -> Handle_2<Self> {
        array = Self::grow_handle(isolate, array, index);
        array.set(index, value);
        array
    }

    pub unsafe fn right_trim(&self, isolate: Ptr<Isolate>, new_capacity: u32) {
        // DCHECK_NE(map(), ReadOnlyRoots{isolate}.fixed_cow_array_map());
        <TaggedArrayBase<Self, Object>>::right_trim(self, isolate, new_capacity);
    }

    /// Right-trims the array, and canonicalizes length 0 to empty_fixed_array.
    pub unsafe fn right_trim_or_empty_direct_handle(
        isolate: Ptr<Isolate>,
        array: DirectHandle<Self>,
        new_length: u32,
    ) -> DirectHandle<Self> {
        if new_length == 0 {
            return DirectHandle::from_handle(isolate.factory().empty_fixed_array());
        }
        array.right_trim(isolate, new_length);
        array
    }

    pub unsafe fn right_trim_or_empty_handle(
        isolate: Ptr<Isolate>,
        array: Handle_2<Self>,
        new_length: u32,
    ) -> Handle_2<Self> {
        if new_length == 0 {
            return isolate.factory().empty_fixed_array();
        }
        array.right_trim(isolate, new_length);
        array
    }
}

impl ArrayList {
    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        mut array: DirectHandle<Self>,
        obj: TaggedSmi,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let length = *Ptr::to(&mut array.ulength()).value_move();
        let new_length = length.wrapping_add(1);
        array = Self::ensure_space(isolate, array, new_length, allocation);
        // DCHECK_EQ(array->ulength().value(), length);
        array.set_value(length, TaggedObject::from_tagged_impl(obj.base), WriteBarrierMode::SKIP_WRITE_BARRIER);
        array.set_length(new_length);
        array
    }

    pub unsafe fn add_object(
        isolate: Ptr<Isolate>,
        mut array: DirectHandle<Self>,
        obj: DirectHandle<Object, Handle<Object>>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let length = *Ptr::to(&mut array.ulength()).value_move();
        let new_length = length.wrapping_add(1);
        array = Self::ensure_space(isolate, array, new_length, allocation);
        // DCHECK_EQ(array->ulength().value(), length);
        array.set_value(length, obj.deref_object(), DEFAULT_MODE);
        array.set_length(new_length);
        array
    }

    pub unsafe fn add_object_object(
        isolate: Ptr<Isolate>,
        mut array: DirectHandle<Self>,
        obj0: DirectHandle<Object, Handle<Object>>,
        obj1: DirectHandle<Object, Handle<Object>>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let length = *Ptr::to(&mut array.ulength()).value_move();
        let new_length = length.wrapping_add(2);
        array = Self::ensure_space(isolate, array, new_length, allocation);
        // DCHECK_EQ(array->ulength().value(), length);
        array.set_value(length, obj0.deref_object(), DEFAULT_MODE);
        array.set_value(length.wrapping_add(1), obj1.deref_object(), DEFAULT_MODE);
        array.set_length(new_length);
        array
    }

    pub unsafe fn to_fixed_array(
        isolate: Ptr<Isolate>,
        array: DirectHandle<Self>,
        allocation: AllocationType,
    ) -> DirectHandle<FixedArray> {
        let length = *Ptr::to(&mut array.ulength()).value_move();
        if length == 0 {
            return DirectHandle::from_handle(isolate.factory().empty_fixed_array());
        }
        let result = <DirectHandle<FixedArray>>::from_handle(FixedArray::make_isolate(
            isolate,
            length,
            allocation,
            AllocationHint::new(),
        ));
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(WriteBarrierModeScope, mut mode = result.get_write_barrier_mode(no_gc));
        let dst_slot = result.raw_field_of_element_at(0);
        let src_slot = array.raw_field_of_element_at(0);
        isolate.heap_mut().copy_range_compressed_object_slot(
            result.deref().base,
            dst_slot,
            src_slot,
            length,
            mode.deref(),
        );
        result
    }

    /// Right-trim the array.
    /// Invariant: 0 < new_length <= length()
    pub unsafe fn right_trim(&self, isolate: Ptr<Isolate>, new_capacity: u32) {
        TaggedArrayBase::<Self, Object, HeapObject>::right_trim(self, isolate, new_capacity);
        if new_capacity < *Ptr::to(&mut self.ulength()).value_move() {
            self.set_length(new_capacity);
        }
    }

    pub unsafe fn ensure_space(
        isolate: Ptr<Isolate>,
        array: DirectHandle<Self>,
        length: u32,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        rt::dcheck!(0 < length);
        let old_capacity = *Ptr::to(&mut array.capacity()).value_move();
        if old_capacity >= length {
            return array;
        }
        let old_length = *Ptr::to(&mut array.ulength()).value_move();
        // Ensure calculation matches CodeStubAssembler::array_list_ensure_space.
        let new_capacity = length.wrapping_add((length / 2).max(2));
        let new_array = Self::make_isolate(isolate, new_capacity, allocation);
        let no_gc = DisallowGarbageCollection::new();
        new_array.set_length(old_length);
        rt::object!(WriteBarrierModeScope, mut mode = new_array.get_write_barrier_mode(no_gc));
        TaggedArrayBase::<Self, Object, HeapObject>::copy_elements(
            isolate,
            new_array.deref(),
            0,
            array.deref(),
            0,
            old_length,
            mode.deref(),
        );
        new_array
    }
}

impl WeakArrayList {
    pub unsafe fn add_to_end(
        isolate: Ptr<Isolate>,
        mut array: Handle_2<Self>,
        value: MaybeObjectDirectHandle,
    ) -> Handle_2<Self> {
        let mut length = *Ptr::to(&mut array.length()).value_move();
        array = Self::ensure_space(isolate, array, length.wrapping_add(1), AllocationType::Young);
        let raw = array.deref();
        // Reload length; GC might have removed elements from the array.
        length = *Ptr::to(&mut raw.length()).value_move();
        raw.set_maybe_object(length, value.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw.set_length(length.wrapping_add(1));
        array
    }

    pub unsafe fn add_to_end_with_value2(
        isolate: Ptr<Isolate>,
        mut array: Handle_2<Self>,
        value1: MaybeObjectDirectHandle,
        value2: TaggedSmi,
    ) -> Handle_2<Self> {
        let mut length = *Ptr::to(&mut array.length()).value_move();
        array = Self::ensure_space(isolate, array, length.wrapping_add(2), AllocationType::Young);
        let raw = array.deref();
        // Reload length; GC might have removed elements from the array.
        length = *Ptr::to(&mut array.length()).value_move();
        raw.set_maybe_object(length, value1.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw.set(length.wrapping_add(1), value2);
        raw.set_length(length.wrapping_add(2));
        array
    }

    /// Appends an element to the array and possibly compacts and shrinks live weak
    /// references to the start of the collection. Only use this method when
    /// indices to elements can change.
    pub unsafe fn append(
        isolate: Ptr<Isolate>,
        mut array: DirectHandle<Self>,
        value: MaybeObjectDirectHandle,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let raw = array.deref();
        let length = *Ptr::to(&mut raw.length()).value_move();
        if length < *Ptr::to(&mut raw.capacity()).value_move() {
            raw.set_maybe_object(length, value.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            raw.set_length(length + 1);
            return array;
        }
        // Not enough space in the array left, either grow, shrink or
        // compact the array.
        let new_length = raw.count_live_elements().wrapping_add(1);
        let shrink = new_length < length / 4;
        let grow = 3 * (length / 4) < new_length;
        if shrink || grow {
            // Grow or shrink array and compact out-of-place.
            let new_capacity = Self::capacity_for_length(new_length);
            array = isolate.factory().compact_weak_array_list(array, new_capacity, allocation);
        } else {
            // Perform compaction in the current array.
            array.compact(isolate);
        }
        // Now append value to the array, there should always be enough space now.
        // DCHECK_LT(array->length(), array->capacity());
        let raw = array.deref();
        // Reload length, allocation might have killed some weak refs.
        let index = *Ptr::to(&mut raw.length()).value_move();
        raw.set_maybe_object(index, value.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw.set_length(index.wrapping_add(1));
        array
    }

    pub unsafe fn compact(&self, isolate: Ptr<Isolate>) {
        let length = *Ptr::to(&mut self.length()).value_move();
        let mut new_length: u32 = 0;
        for i in 0..length {
            let value = self.get(i);
            if !value.is_cleared_weak() {
                if new_length != i {
                    self.set_maybe_object(new_length, value, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                }
                new_length = new_length.wrapping_add(1);
            }
        }
        self.set_length(new_length);
    }

    pub unsafe fn is_full(&self) -> bool { eq_2(self.length(), self.capacity()) }

    pub unsafe fn ensure_space(
        isolate: Ptr<Isolate>,
        mut array: Handle_2<Self>,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_2<Self> {
        let capacity = *Ptr::to(&mut array.capacity()).value_move();
        if capacity < length {
            let grow_by = Self::capacity_for_length(length).wrapping_sub(capacity);
            array =
                isolate.factory().copy_weak_array_list_and_grow(DirectHandle::from_handle(array), grow_by, allocation);
        }
        array
    }

    /// Returns the number of non-cleaned weak references in the array.
    pub unsafe fn count_live_weak_references(&self) -> u32 {
        let mut live_weak_references: u32 = 0;
        let len = *Ptr::to(&mut self.length()).value_move();
        for i in 0..len {
            if self.get(i).is_weak_weak() {
                live_weak_references = live_weak_references.wrapping_add(1);
            }
        }
        live_weak_references
    }

    /// Returns the number of non-cleaned elements in the array.
    pub unsafe fn count_live_elements(&self) -> u32 {
        let mut non_cleared_objects: u32 = 0;
        let len = *Ptr::to(&mut self.length()).value_move();
        for i in 0..len {
            if !self.get(i).is_cleared_weak() {
                non_cleared_objects = non_cleared_objects.wrapping_add(1);
            }
        }
        non_cleared_objects
    }

    pub unsafe fn remove_one(&self, value: MaybeObjectDirectHandle) -> bool {
        let len = *Ptr::to(&mut self.length()).value_move();
        rt::dcheck!(len <= MAX_INT as u32);
        let last_index = (len as i32).wrapping_sub(1);
        // Optimize for the most recently added element to be removed again.
        let cleared_value = maybe_object::cleared_value();
        let mut i = last_index;
        while i >= 0 {
            'next: {
                if self.get(i as u32).ne(value.deref().base) {
                    break 'next;
                }
                // Move the last element into this slot (or no-op, if this is the last
                // slot).
                self.set_maybe_object(i as u32, self.get(last_index as u32), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                self.set_maybe_object(
                    last_index as u32,
                    TaggedUnion::from_tagged_cleared_weak_value(cleared_value),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                self.set_length(last_index as u32);
                return true;
            }
            i -= 1;
        }
        false
    }

    pub unsafe fn contains(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        let len = *Ptr::to(&mut self.length()).value_move();
        for i in 0..len {
            if self.get(i).eq(value.base) {
                return true;
            }
        }
        false
    }
}
