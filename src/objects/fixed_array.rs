// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-array-inl.h, src/objects/fixed-array.cc, src/objects/fixed-array.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::optional;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::atomic_utils::{AsAtomicImpl, AsAtomicImplCastHelper};
use crate::src::base::logging::{check_le, check_le_3, cmp_gt_impl_lhs_i32, fatal_no_security_impact, v8_fatal};
use crate::src::base::strong_alias::{StrongAlias, eq_2};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationAlignment, AllocationHint, AllocationType, HeapObjectReferenceType,
    MAX_REGULAR_HEAP_OBJECT_SIZE, RELAXED_LOAD, RELAXED_STORE, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag,
    TAGGED_SIZE, UINT32_SIZE,
};
use crate::src::common::ptr_compr::{MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle, handle_local_isolate};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{CopyOrMoveRangeImpl, Heap, HeapCopyRangeClosure, HeapCopyRangeClosure_2};
use crate::src::heap::heap_write_barrier::{ForValue, WriteBarrier, WriteBarrierModeScope};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::json::json_parser::JsonParserBuildJsonArrayClosure_2;
use crate::src::objects::{descriptor_array, maybe_object};
use crate::src::objects::arguments::{OffsetOfDataStart, SloppyArgumentsElements};
use crate::src::objects::casting::{cast, cast_ptr, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, New_2};
use crate::src::objects::contexts::{Context, Objects, Objects_2, ScriptContextTable};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::fixed_array_base::{FixedArrayBase, MAX_FIXED_ARRAY_CAPACITY, TrustedFixedArrayBase};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_the_hole_object;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedObject, TaggedSmi, TaggedSmiUnionTrustedObject,
    TaggedSmiUnionTrustedObjectTrustedObject, TaggedUnion, Weak,
};
use crate::src::objects::tagged_field::{
    ReleaseStoreNoWriteBarrier, TaggedMember, TaggedMemberSmiTrustedObjectTrustedCage,
    TaggedMemberSmiTrustedObjectTrustedObject,
};
use crate::src::objects::tagged_impl::{New, TaggedImpl};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{Union, UnionHeapObject, UnionTrustedObject, Union_2};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable, get_read_only_roots};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase<Derived, ElementT_, Super = FixedArrayBase> {
    pub base: Super,
    pub _of: std::marker::PhantomData<(Derived, ElementT_)>,
}

pub type TaggedArrayBaseArrayList = TaggedArrayBase<ArrayList, Object, HeapObject>;

pub type TaggedArrayBaseProtectedFixedArray =
    TaggedArrayBase<ProtectedFixedArray, Union<Smi, TrustedObject>, TrustedFixedArrayBase>;

pub type TaggedArrayBaseProtectedWeakFixedArray =
    TaggedArrayBase<ProtectedWeakFixedArray, UnionTrustedObject, TrustedFixedArrayBase>;

pub type TaggedArrayBaseScriptContextTable = TaggedArrayBase<ScriptContextTable, Context, HeapObject>;

pub type TaggedArrayBaseSloppyArgumentsElements = TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>;

pub type TaggedArrayBaseTrustedFixedArray = TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>;

pub type TaggedArrayBaseTrustedWeakFixedArray =
    TaggedArrayBase<TrustedWeakFixedArray, UnionHeapObject, TrustedFixedArrayBase>;

pub type TaggedArrayBaseWeakArrayList = TaggedArrayBase<WeakArrayList, UnionHeapObject, HeapObject>;

impl<Derived: Copy, ElementT_: Copy, Super: Copy> TaggedArrayBase<Derived, ElementT_, Super> {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut Derived { this as *mut Derived }

    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const Derived { this as *const Derived }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32>
    where
        Self: CapacityField_2,
    {
        StrongAlias::<HeapObjectSizeTag, u32>::new(*<Self as CapacityField_2>::capacity_field(this))
    }

    #[inline]
    pub unsafe fn capacity_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32>
    where
        Self: CapacityField_2,
    {
        StrongAlias::<HeapObjectSizeTag, u32>::from_move(AsAtomicImpl::<i32>::acquire_load_const::<u32>(
            <Self as CapacityField_2>::capacity_field(this),
        ))
    }

    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32)
    where
        Self: CapacityField,
    {
        *<Self as CapacityField>::capacity_field(this) = value;
    }

    #[inline]
    pub unsafe fn set_capacity_with_release_store_tag(this: *mut Self, value: u32, p2: ReleaseStoreTag)
    where
        Self: CapacityField,
    {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            <Self as CapacityField>::capacity_field(this),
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

    // Index is never supposed to be negative.
    // See https://crbug.com/441221573.

    #[inline]
    pub unsafe fn get_u32(this: *const Self, index: u32) -> Tagged<ElementT_>
    where
        Derived: Objects<ElementT_, MainCage>,
    {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        <TaggedMember<ElementT_>>::relaxed_load::<Tagged<ElementT_>>(
            (<Derived as Objects<ElementT_, MainCage>>::objects(Self::derived_const(this))
                as *const TaggedMember<ElementT_>)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn get_with_acquire_load_tag<T: Copy>(this: *const Self, index: u32, p2: AcquireLoadTag) -> T
    where
        T: New<usize>,
        Derived: Objects<ElementT_, MainCage>,
    {
        <TaggedMember<ElementT_>>::acquire_load::<T>(
            (<Derived as Objects<ElementT_, MainCage>>::objects(Self::derived_const(this))
                as *const TaggedMember<ElementT_>)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_value_release_store_tag<T: Copy>(
        this: *mut Self,
        index: u32,
        value: T,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) where
        TaggedMember<ElementT_>: ReleaseStoreNoWriteBarrier<T>,
        WriteBarrier: ForValue<T, ElementT_>,
        Derived: Objects_2<ElementT_>,
    {
        <TaggedMember<ElementT_>>::release_store::<T>(
            (<Derived as Objects_2<ElementT_>>::objects(Self::derived(this)) as *mut TaggedMember<ElementT_>)
                .offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn copy_elements<T: Copy>(
        isolate: *mut Isolate,
        dst: Tagged<Derived>,
        dst_index: u32,
        src: Tagged<Derived>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) where
        T: New_2,
        Derived: Objects_2<ElementT_>,
        *mut Heap: CopyOrMoveRangeImpl<T, HeapCopyRangeClosure<T>, HeapCopyRangeClosure_2<T>>,
    {
        if len == 0 {
            return;
        }
        let dst_slot = <T as New_2>::new(
            (<Derived as Objects_2<ElementT_>>::objects(dst.arrow()) as *mut TaggedMember<ElementT_>)
                .offset(dst_index as isize)
                as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        );
        let src_slot = <T as New_2>::new(
            (<Derived as Objects_2<ElementT_>>::objects(src.arrow()) as *mut TaggedMember<ElementT_>)
                .offset(src_index as isize)
                as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        );
        Heap::copy_range::<T>(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }

    /// Due to right-trimming (which creates a filler object before publishing the
    /// length through a release-store, see Heap::right_trim_array), concurrent
    /// visitors need to read the length with acquire semantics.
    #[inline]
    pub unsafe fn allocated_size(this: *const Self) -> i32
    where
        Derived: OffsetOfDataStart,
        Self: CapacityField_2,
    {
        Self::size_for(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::capacity_with_acquire_load_tag(
            this,
            ACQUIRE_LOAD,
        )) as i32)
    }

    /// Gives access to raw memory which stores the array's data.
    #[inline]
    pub unsafe fn raw_field_of_first_element<T: Copy, U: Copy>(this: *const Self) -> T
    where
        T: New_2,
        Derived: Objects<ElementT_, U>,
    {
        Self::raw_field_of_element_at::<T, U>(this, 0)
    }

    #[inline]
    pub unsafe fn raw_field_of_element_at<T: Copy, U: Copy>(this: *const Self, index: u32) -> T
    where
        T: New_2,
        Derived: Objects<ElementT_, U>,
    {
        <T as New_2>::new(
            (<Derived as Objects<ElementT_, U>>::objects(Self::derived_const(this))
                as *const TaggedMember<ElementT_, V8HeapCompressionSchemeImpl<U>>)
                .offset(index as isize) as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        )
    }

    pub unsafe fn allocate<const N: u16>(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional<PerThreadAssertScopeEmpty<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<Derived>
    where
        Derived: OffsetOfDataStart,
        Self: CapacityField,
    {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = unchecked_cast_heap_object::<Tagged<Derived>>(FactoryBase::<Factory>::allocate_raw_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Self::size_for(capacity as i32),
            allocation,
            hint,
            AllocationAlignment::TaggedAligned,
        ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let map = cast::<TaggedObject, Tagged<Map>, Map, Object>(roots.object_at(RootIndex::root_index(N)));
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.arrow() as *mut HeapObject,
            isolate,
            map,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.arrow() as *mut Self, capacity);
        handle::<Tagged<Derived>, Derived>(xs, isolate)
    }

    pub unsafe fn allocate_local_isolate<const N: u16>(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut optional<PerThreadAssertScopeEmpty<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<Derived>
    where
        Derived: OffsetOfDataStart,
        Self: CapacityField,
    {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = unchecked_cast_heap_object::<Tagged<Derived>>(FactoryBase::<LocalFactory>::allocate_raw_array(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            Self::size_for(capacity as i32),
            allocation,
            hint,
            AllocationAlignment::TaggedAligned,
        ));
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        let map = cast::<TaggedObject, Tagged<Map>, Map, Object>(roots.object_at(RootIndex::root_index(N)));
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.arrow() as *mut HeapObject,
            isolate,
            map,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.arrow() as *mut Self, capacity);
        handle_local_isolate::<Tagged<Derived>, Derived>(xs, isolate)
    }

    #[inline]
    pub unsafe fn new_capacity_for_index(index: u32, old_capacity: u32) -> u32 {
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

impl TaggedArrayBaseArrayList {
    #[inline]
    pub unsafe fn capacity_field_array_list(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).capacity }

    #[inline]
    pub unsafe fn capacity_field_const_array_list(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).capacity
    }
}

impl<Derived: Copy, ElementT_: Copy> TaggedArrayBase<Derived, ElementT_> {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 {
        &raw mut (*(Self::derived(this) as *mut FixedArrayBase)).length
    }

    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*(Self::derived_const(this) as *const FixedArrayBase)).length
    }
}

impl<Derived: Copy, ElementT_: Copy> TaggedArrayBase<Derived, ElementT_, TrustedFixedArrayBase> {
    #[inline]
    pub unsafe fn capacity_field_2(this: *mut Self) -> *mut u32 {
        &raw mut (*(Self::derived(this) as *mut TrustedFixedArrayBase)).length
    }

    #[inline]
    pub unsafe fn capacity_field_const_2(this: *const Self) -> *const u32 {
        &raw const (*(Self::derived_const(this) as *const TrustedFixedArrayBase)).length
    }
}

impl TaggedArrayBaseScriptContextTable {
    #[inline]
    pub unsafe fn capacity_field_script_context_table(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).capacity
    }

    #[inline]
    pub unsafe fn capacity_field_const_script_context_table(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).capacity
    }
}

impl TaggedArrayBaseWeakArrayList {
    #[inline]
    pub unsafe fn capacity_field_weak_array_list(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).capacity
    }

    #[inline]
    pub unsafe fn set_maybe_object(
        this: *mut Self,
        index: u32,
        value: TaggedMaybeObject,
        tag: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionHeapObject>>::relaxed_store::<TaggedMaybeObject>(
            (WeakArrayList::objects(Self::derived(this)) as *mut TaggedMember<UnionHeapObject>).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }
}

pub const DEFAULT_MODE: WriteBarrierMode = WriteBarrierMode::UPDATE_WRITE_BARRIER;

impl TaggedArrayBase<RegExpMatchInfo, Smi> {
    pub const DEFAULT_MODE: WriteBarrierMode = WriteBarrierMode::SKIP_WRITE_BARRIER;

    #[inline]
    pub unsafe fn get_regexp_match_info(this: *const Self, index: u32) -> TaggedSmi {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        <TaggedMember<Smi>>::relaxed_load_smi(
            (RegExpMatchInfo::objects_const(Self::derived_const(this)) as *const TaggedMember<Smi>)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_value_regexp_match_info(this: *mut Self, index: u32, value: TaggedSmi, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        <TaggedMember<Smi>>::relaxed_store_smi(
            (RegExpMatchInfo::objects(Self::derived(this)) as *mut TaggedMember<Smi>).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }
}

pub const ELEMENT_SIZE: i32 = TAGGED_SIZE;

/// Maximal allowed capacity, in number of elements. Chosen s.t. the byte size
/// fits into a Smi which is necessary for being able to create a free space
/// filler.
pub const MAX_CAPACITY: u32 = MAX_FIXED_ARRAY_CAPACITY;

pub trait CapacityField: Sized {
    unsafe fn capacity_field(this: *mut Self) -> *mut u32;
}

impl CapacityField for TaggedArrayBaseArrayList {
    #[inline(always)]
    unsafe fn capacity_field(this: *mut Self) -> *mut u32 { TaggedArrayBaseArrayList::capacity_field_array_list(this) }
}

impl<Derived: Copy, ElementT_: Copy> CapacityField for TaggedArrayBase<Derived, ElementT_> {
    #[inline(always)]
    unsafe fn capacity_field(this: *mut Self) -> *mut u32 {
        <TaggedArrayBase<Derived, ElementT_>>::capacity_field(this)
    }
}

impl<Derived: Copy, ElementT_: Copy> CapacityField for TaggedArrayBase<Derived, ElementT_, TrustedFixedArrayBase> {
    #[inline(always)]
    unsafe fn capacity_field(this: *mut Self) -> *mut u32 {
        TaggedArrayBase::<Derived, ElementT_, TrustedFixedArrayBase>::capacity_field_2(this)
    }
}

impl CapacityField for TaggedArrayBaseScriptContextTable {
    #[inline(always)]
    unsafe fn capacity_field(this: *mut Self) -> *mut u32 {
        TaggedArrayBaseScriptContextTable::capacity_field_script_context_table(this)
    }
}

impl CapacityField for TaggedArrayBaseWeakArrayList {
    #[inline(always)]
    unsafe fn capacity_field(this: *mut Self) -> *mut u32 {
        TaggedArrayBaseWeakArrayList::capacity_field_weak_array_list(this)
    }
}

pub trait CapacityField_2: Sized {
    unsafe fn capacity_field(this: *const Self) -> *const u32;
}

impl CapacityField_2 for TaggedArrayBaseArrayList {
    #[inline(always)]
    unsafe fn capacity_field(this: *const Self) -> *const u32 {
        TaggedArrayBaseArrayList::capacity_field_const_array_list(this)
    }
}

impl<Derived: Copy, ElementT_: Copy> CapacityField_2 for TaggedArrayBase<Derived, ElementT_> {
    #[inline(always)]
    unsafe fn capacity_field(this: *const Self) -> *const u32 {
        <TaggedArrayBase<Derived, ElementT_>>::capacity_field_const(this)
    }
}

impl<Derived: Copy, ElementT_: Copy> CapacityField_2 for TaggedArrayBase<Derived, ElementT_, TrustedFixedArrayBase> {
    #[inline(always)]
    unsafe fn capacity_field(this: *const Self) -> *const u32 {
        TaggedArrayBase::<Derived, ElementT_, TrustedFixedArrayBase>::capacity_field_const_2(this)
    }
}

impl CapacityField_2 for TaggedArrayBaseScriptContextTable {
    #[inline(always)]
    unsafe fn capacity_field(this: *const Self) -> *const u32 {
        TaggedArrayBaseScriptContextTable::capacity_field_const_script_context_table(this)
    }
}

pub trait Capacity: Sized {
    unsafe fn capacity(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32>;
}

impl<Derived: Copy, ElementT_: Copy, Super: Copy> Capacity for TaggedArrayBase<Derived, ElementT_, Super>
where
    Self: CapacityField_2,
{
    #[inline(always)]
    unsafe fn capacity(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        TaggedArrayBase::<Derived, ElementT_, Super>::capacity(this)
    }
}

pub trait SetCapacity: Sized {
    unsafe fn set_capacity(this: *mut Self, value: u32, p2: ReleaseStoreTag);
}

impl<Derived: Copy, ElementT_: Copy, Super: Copy> SetCapacity for TaggedArrayBase<Derived, ElementT_, Super>
where
    Self: CapacityField,
{
    #[inline(always)]
    unsafe fn set_capacity(this: *mut Self, value: u32, p2: ReleaseStoreTag) {
        TaggedArrayBase::<Derived, ElementT_, Super>::set_capacity_with_release_store_tag(this, value, p2)
    }
}

pub trait SizeFor: Sized {
    unsafe fn size_for(capacity: i32) -> i32;
}

impl<Derived: Copy, ElementT_: Copy, Super: Copy> SizeFor for TaggedArrayBase<Derived, ElementT_, Super>
where
    Derived: OffsetOfDataStart,
{
    #[inline(always)]
    unsafe fn size_for(capacity: i32) -> i32 { TaggedArrayBase::<Derived, ElementT_, Super>::size_for(capacity) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray {
    pub base: TaggedArrayBase<FixedArray, Object>,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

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
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember<Object>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<Object>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

impl OffsetOfDataStart for FixedArray {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { FixedArray::offset_of_data_start_fixed_array() }
}

impl Objects<Object, MainCage> for FixedArray {
    #[inline(always)]
    unsafe fn objects(this: *const Self) -> *const [TaggedMember<Object>; 0] { FixedArray::objects_const(this) }
}

impl Objects_2<Object> for FixedArray {
    #[inline(always)]
    unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<Object>; 0] { FixedArray::objects(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedArray {
    pub base: TaggedArrayBaseTrustedFixedArray,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

impl TrustedFixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::TrustedFixedArrayMap;

    pub const MAX_LENGTH: u32 = MAX_CAPACITY;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember<Object>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<Object>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

impl OffsetOfDataStart for TrustedFixedArray {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { TrustedFixedArray::offset_of_data_start() }
}

impl Objects<Object, MainCage> for TrustedFixedArray {
    #[inline(always)]
    unsafe fn objects(this: *const Self) -> *const [TaggedMember<Object>; 0] { TrustedFixedArray::objects_const(this) }
}

impl Objects_2<Object> for TrustedFixedArray {
    #[inline(always)]
    unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<Object>; 0] { TrustedFixedArray::objects(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedFixedArray {
    pub base: TaggedArrayBaseProtectedFixedArray,
    pub flexible_array_member_data: [TaggedMemberSmiTrustedObjectTrustedCage; 0],
}

impl ProtectedFixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::ProtectedFixedArrayMap;

    pub const MAX_LENGTH: u32 = MAX_CAPACITY;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMemberSmiTrustedObjectTrustedCage; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMemberSmiTrustedObjectTrustedCage; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

impl OffsetOfDataStart for ProtectedFixedArray {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { ProtectedFixedArray::offset_of_data_start() }
}

impl Objects<Union<Smi, TrustedObject>, TrustedCage> for ProtectedFixedArray {
    #[inline(always)]
    unsafe fn objects(this: *const Self) -> *const [TaggedMemberSmiTrustedObjectTrustedCage; 0] {
        ProtectedFixedArray::objects_const(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayExact {
    pub base: FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakFixedArray {
    pub base: TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
    pub flexible_array_member_data: [TaggedMember<UnionHeapObject>; 0],
}

impl WeakFixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::WeakFixedArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start_weak_fixed_array() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember<UnionHeapObject>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<UnionHeapObject>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

#[cfg(feature = "builtins")]
impl descriptor_array::OffsetOfDataStart<TransitionArray> for WeakFixedArray {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { WeakFixedArray::offset_of_data_start_transition_array() }
}

impl OffsetOfDataStart for WeakFixedArray {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { WeakFixedArray::offset_of_data_start_weak_fixed_array() }
}

impl Objects<UnionHeapObject, MainCage> for WeakFixedArray {
    #[inline(always)]
    unsafe fn objects(this: *const Self) -> *const [TaggedMember<UnionHeapObject>; 0] {
        WeakFixedArray::objects_const(this)
    }
}

impl Objects_2<UnionHeapObject> for WeakFixedArray {
    #[inline(always)]
    unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<UnionHeapObject>; 0] { WeakFixedArray::objects(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakHomomorphicFixedArray {
    pub base: TaggedArrayBase<WeakHomomorphicFixedArray, UnionHeapObject>,
    pub flexible_array_member_data: [TaggedMember<UnionHeapObject>; 0],
}

impl WeakHomomorphicFixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::WeakHomomorphicFixedArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember<UnionHeapObject>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<UnionHeapObject>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

impl OffsetOfDataStart for WeakHomomorphicFixedArray {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { WeakHomomorphicFixedArray::offset_of_data_start() }
}

impl Objects<UnionHeapObject, MainCage> for WeakHomomorphicFixedArray {
    #[inline(always)]
    unsafe fn objects(this: *const Self) -> *const [TaggedMember<UnionHeapObject>; 0] {
        WeakHomomorphicFixedArray::objects_const(this)
    }
}

impl Objects_2<UnionHeapObject> for WeakHomomorphicFixedArray {
    #[inline(always)]
    unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<UnionHeapObject>; 0] {
        WeakHomomorphicFixedArray::objects(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedWeakFixedArray {
    pub base: TaggedArrayBaseTrustedWeakFixedArray,
    pub flexible_array_member_data: [TaggedMember<UnionHeapObject>; 0],
}

impl TrustedWeakFixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::TrustedWeakFixedArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember<UnionHeapObject>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<UnionHeapObject>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

impl OffsetOfDataStart for TrustedWeakFixedArray {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { TrustedWeakFixedArray::offset_of_data_start() }
}

impl Objects<UnionHeapObject, MainCage> for TrustedWeakFixedArray {
    #[inline(always)]
    unsafe fn objects(this: *const Self) -> *const [TaggedMember<UnionHeapObject>; 0] {
        TrustedWeakFixedArray::objects_const(this)
    }
}

impl Objects_2<UnionHeapObject> for TrustedWeakFixedArray {
    #[inline(always)]
    unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<UnionHeapObject>; 0] {
        TrustedWeakFixedArray::objects(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedWeakFixedArray {
    pub base: TaggedArrayBaseProtectedWeakFixedArray,
    pub flexible_array_member_data: [TaggedMemberSmiTrustedObjectTrustedObject; 0],
}

impl ProtectedWeakFixedArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::ProtectedWeakFixedArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMemberSmiTrustedObjectTrustedObject; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMemberSmiTrustedObjectTrustedObject; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

impl OffsetOfDataStart for ProtectedWeakFixedArray {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { ProtectedWeakFixedArray::offset_of_data_start() }
}

impl Objects<UnionTrustedObject, TrustedCage> for ProtectedWeakFixedArray {
    #[inline(always)]
    unsafe fn objects(this: *const Self) -> *const [TaggedMemberSmiTrustedObjectTrustedObject; 0] {
        ProtectedWeakFixedArray::objects_const(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayList {
    pub base: TaggedArrayBaseWeakArrayList,
    pub capacity: u32,
    pub length: u32,
    pub flexible_array_member_data: [TaggedMember<UnionHeapObject>; 0],
}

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
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember<UnionHeapObject>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<UnionHeapObject>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

impl OffsetOfDataStart for WeakArrayList {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { WeakArrayList::offset_of_data_start() }
}

impl Objects<UnionHeapObject, MainCage> for WeakArrayList {
    #[inline(always)]
    unsafe fn objects(this: *const Self) -> *const [TaggedMember<UnionHeapObject>; 0] {
        WeakArrayList::objects_const(this)
    }
}

impl Objects_2<UnionHeapObject> for WeakArrayList {
    #[inline(always)]
    unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<UnionHeapObject>; 0] { WeakArrayList::objects(this) }
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn size_for_capacity(capacity: u32) -> i32 { TaggedArrayBaseWeakArrayList::size_for(capacity as i32) }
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
    pub base: TaggedArrayBaseArrayList,
    pub capacity: u32,
    pub length: u32,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

impl ArrayList {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::ArrayListMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember<Object>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<Object>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

impl OffsetOfDataStart for ArrayList {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { ArrayList::offset_of_data_start() }
}

impl Objects<Object, MainCage> for ArrayList {
    #[inline(always)]
    unsafe fn objects(this: *const Self) -> *const [TaggedMember<Object>; 0] { ArrayList::objects_const(this) }
}

impl Objects_2<Object> for ArrayList {
    #[inline(always)]
    unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<Object>; 0] { ArrayList::objects(this) }
}

impl<Derived: Copy, Super: Copy> TaggedArrayBase<Derived, Object, Super> {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> TaggedObject
    where
        Derived: Objects<Object, MainCage>,
    {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        <TaggedMember<Object>>::relaxed_load::<TaggedObject>(
            (<Derived as Objects<Object, MainCage>>::objects(Self::derived_const(this)) as *const TaggedMember<Object>)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, index: u32, value: TaggedObject, mode: WriteBarrierMode)
    where
        Derived: Objects_2<Object>,
    {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        <TaggedMember<Object>>::relaxed_store::<TaggedObject>(
            (<Derived as Objects_2<Object>>::objects(Self::derived(this)) as *mut TaggedMember<Object>)
                .offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: TaggedSmi)
    where
        Derived: Objects_2<Object>,
    {
        Self::set_value(this, index, TaggedObject::from_tagged_impl(value.base), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    /// Right-trim the array.
    /// Invariant: 0 < new_length <= length()
    #[inline]
    pub unsafe fn right_trim(this: *mut Self, isolate: *mut Isolate, new_capacity: u32)
    where
        Self: CapacityField_2 + CapacityField,
        Derived: OffsetOfDataStart,
    {
        let old_capacity = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::capacity(this));
        // Due to possible canonicalization.
        let _cmp = cmp_gt_impl_lhs_i32::<u32>(new_capacity, 0);
        rt::check!(_cmp, v8_fatal, c"new_capacity > 0");
        check_le_3!(new_capacity, old_capacity, c"new_capacity <= old_capacity");
        if new_capacity == old_capacity {
            return;
        }
        Heap::right_trim_array::<Derived, { ELEMENT_SIZE }, TaggedArrayBase<Derived, Object, Super>>(
            Isolate::heap(isolate),
            cast_ptr::<TaggedArrayBase<Derived, Object, Super>, Derived, Tagged<TaggedArrayBase<Derived, Object, Super>>>(
                this,
                SourceLocation::current_if_debug(),
            ),
            new_capacity,
            old_capacity,
        );
    }
}

impl TaggedArrayBaseProtectedFixedArray {
    #[inline]
    pub unsafe fn get_protected_fixed_array(this: *const Self, index: u32) -> TaggedSmiUnionTrustedObject {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMemberSmiTrustedObjectTrustedCage::relaxed_load::<TaggedSmiUnionTrustedObject>(
            (ProtectedFixedArray::objects_const(Self::derived_const(this))
                as *const TaggedMemberSmiTrustedObjectTrustedCage)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_value_protected_fixed_array(
        this: *mut Self,
        index: u32,
        value: TaggedSmiUnionTrustedObject,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMemberSmiTrustedObjectTrustedCage::relaxed_store::<TaggedSmiUnionTrustedObject>(
            (ProtectedFixedArray::objects(Self::derived(this)) as *mut TaggedMemberSmiTrustedObjectTrustedCage)
                .offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_smi(this: *mut Self, index: u32, value: TaggedSmi) {
        Self::set_value_protected_fixed_array(
            this,
            index,
            TaggedSmiUnionTrustedObject::from_tagged_smi(value),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }
}

impl TaggedArrayBaseProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn get_protected_weak_fixed_array(
        this: *const Self,
        index: u32,
    ) -> TaggedSmiUnionTrustedObjectTrustedObject {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMemberSmiTrustedObjectTrustedObject::relaxed_load::<TaggedSmiUnionTrustedObjectTrustedObject>(
            (ProtectedWeakFixedArray::objects_const(Self::derived_const(this))
                as *const TaggedMemberSmiTrustedObjectTrustedObject)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_value_protected_weak_fixed_array(
        this: *mut Self,
        index: u32,
        value: TaggedSmiUnionTrustedObjectTrustedObject,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMemberSmiTrustedObjectTrustedObject::relaxed_store::<TaggedSmiUnionTrustedObjectTrustedObject>(
            (ProtectedWeakFixedArray::objects(Self::derived(this)) as *mut TaggedMemberSmiTrustedObjectTrustedObject)
                .offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }
}

impl<Derived: Copy, Super: Copy> TaggedArrayBase<Derived, UnionHeapObject, Super> {
    #[inline]
    pub unsafe fn get_u32_2(this: *const Self, index: u32) -> TaggedMaybeObject
    where
        Derived: Objects<UnionHeapObject, MainCage>,
    {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        <TaggedMember<UnionHeapObject>>::relaxed_load::<TaggedMaybeObject>(
            (<Derived as Objects<UnionHeapObject, MainCage>>::objects(Self::derived_const(this))
                as *const TaggedMember<UnionHeapObject>)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_value_u32(this: *mut Self, index: u32, value: TaggedMaybeObject, mode: WriteBarrierMode)
    where
        Derived: Objects_2<UnionHeapObject>,
    {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        <TaggedMember<UnionHeapObject>>::relaxed_store::<TaggedMaybeObject>(
            (<Derived as Objects_2<UnionHeapObject>>::objects(Self::derived(this))
                as *mut TaggedMember<UnionHeapObject>)
                .offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase<FixedArray, Object> {
    #[inline]
    pub unsafe fn get_with_relaxed_load_tag(this: *const Self, index: u32, p2: RelaxedLoadTag) -> TaggedObject {
        <TaggedMember<Object>>::relaxed_load::<TaggedObject>(
            (FixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember<Object>)
                .offset(index as isize),
        )
    }

    /// Move vs. Copy behaves like memmove vs. memcpy: for Move, the memory
    /// regions may overlap, for Copy they must not overlap.
    #[inline]
    pub unsafe fn move_elements(
        isolate: *mut Isolate,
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
        let dst_slot = CompressedObjectSlot::from_tagged_impl(
            (FixedArray::objects(dst.arrow()) as *mut TaggedMember<Object>).offset(dst_index as isize)
                as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        );
        let src_slot = CompressedObjectSlot::from_tagged_impl(
            (FixedArray::objects(src.arrow()) as *mut TaggedMember<Object>).offset(src_index as isize)
                as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        );
        Heap::move_range::<CompressedObjectSlot>(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }
}

impl TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell> {
    #[inline]
    pub unsafe fn set_value_closure_feedback_cell_array(
        this: *mut Self,
        index: u32,
        value: Tagged<FeedbackCell>,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        <TaggedMember<FeedbackCell>>::relaxed_store::<Tagged<FeedbackCell>>(
            (ClosureFeedbackCellArray::objects(Self::derived(this)) as *mut TaggedMember<FeedbackCell>)
                .offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }
}

pub trait Set<T>: Sized {
    unsafe fn set(
        this: *mut Self,
        index: u32,
        value: TaggedUnion<Union_2<Smi, T, Weak<T>>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    );
}

impl Set<TrustedObject> for TaggedArrayBaseProtectedWeakFixedArray {
    #[inline(always)]
    unsafe fn set(
        this: *mut Self,
        index: u32,
        value: TaggedSmiUnionTrustedObjectTrustedObject,
        mode: WriteBarrierMode,
    ) {
        TaggedArrayBaseProtectedWeakFixedArray::set_value_protected_weak_fixed_array(this, index, value, mode)
    }
}

impl<Derived: Copy, Super: Copy> Set<HeapObject> for TaggedArrayBase<Derived, UnionHeapObject, Super>
where
    Derived: Objects_2<UnionHeapObject>,
{
    #[inline(always)]
    unsafe fn set(this: *mut Self, index: u32, value: TaggedMaybeObject, mode: WriteBarrierMode) {
        TaggedArrayBase::<Derived, UnionHeapObject, Super>::set_value_u32(this, index, value, mode)
    }
}

impl<Derived: Copy, T: Copy, Super: Copy> TaggedArrayBase<Derived, Union_2<Smi, T, Weak<T>>, Super> {
    #[inline]
    pub unsafe fn set_union(this: *mut Self, index: u32, value: TaggedSmi)
    where
        Self: Set<T>,
    {
        <Self as Set<T>>::set(this, index, TaggedUnion::<Union_2<Smi, T, Weak<T>>, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(value), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }
}

impl FixedArray {
    #[inline]
    pub unsafe fn make_isolate(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<Self> {
        if length > FixedArrayBase::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle::from_handle::<ReadOnly<Self>>(RootsTable::empty_fixed_array(Isolate::roots_table(isolate)));
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result =
            cast::<Handle<Self>, Handle<Self>, Self, Self>(<TaggedArrayBase<Self, Object>>::allocate::<
                { Self::MAP_ROOT_INDEX as u16 },
            >(
                isolate, length, &raw mut no_gc, allocation, hint
            ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            <TaggedArrayBase<Self, Object>>::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                result.deref().arrow() as *const TaggedArrayBase<Self, Object>,
            )
            .base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            length as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn make_local_isolate(
        isolate: *mut LocalIsolate,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<Self> {
        if length > FixedArrayBase::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle::from_handle::<ReadOnly<Self>>(RootsTable::empty_fixed_array(LocalIsolate::roots_table(
                isolate,
            )));
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result =
            cast::<Handle<Self>, Handle<Self>, Self, Self>(<TaggedArrayBase<Self, Object>>::allocate_local_isolate::<
                { Self::MAP_ROOT_INDEX as u16 },
            >(
                isolate, length, &raw mut no_gc, allocation, hint
            ));
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            <TaggedArrayBase<Self, Object>>::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                result.deref().arrow() as *const TaggedArrayBase<Self, Object>,
            )
            .base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            length as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn make_isolate_2<T: Copy>(
        isolate: *mut Isolate,
        length: u32,
        elements_callback: JsonParserBuildJsonArrayClosure_2<T>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<Self> {
        if length > FixedArrayBase::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle::from_handle::<ReadOnly<Self>>(RootsTable::empty_fixed_array(Isolate::roots_table(isolate)));
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result =
            cast::<Handle<Self>, Handle<Self>, Self, Self>(<TaggedArrayBase<Self, Object>>::allocate::<
                { Self::MAP_ROOT_INDEX as u16 },
            >(
                isolate, length, &raw mut no_gc, allocation, hint
            ));
        let write_barrier: WriteBarrierMode = if matches!(allocation, AllocationType::Young) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        for i in 0..length {
            <TaggedArrayBase<Self, Object>>::set_value(
                result.arrow().arrow() as *mut TaggedArrayBase<Self, Object>,
                i,
                JsonParserBuildJsonArrayClosure_2::<T>::call(&raw const elements_callback, i),
                write_barrier,
            );
        }
        result
    }
}

impl TrustedFixedArray {
    #[inline]
    pub unsafe fn make<IsolateT: Copy>(
        isolate: *mut IsolateT,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle<Self>
    where
        TaggedArrayBaseTrustedFixedArray: Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>,
    {
        if capacity > Self::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        // TODO(saelo): once we have trusted read-only roots, we can return the
        // empty_trusted_fixed_array here. Currently this isn't possible because the
        // (mutable) empty_trusted_fixed_array will be created via this function.
        // The same is true for the other trusted-space arrays below.

        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result =
            trusted_cast::<Handle<Self>, Handle<Self>, Self, Self>(<TaggedArrayBaseTrustedFixedArray as Allocate<
                IsolateT,
                Self,
                { Self::MAP_ROOT_INDEX as u16 },
            >>::allocate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ));
        memset_tagged_slot_base::<CompressedObjectSlot>(
            TaggedArrayBaseTrustedFixedArray::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                result.deref().arrow() as *const TaggedArrayBaseTrustedFixedArray,
            )
            .base,
            TaggedMaybeObject::from_tagged_smi(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl ProtectedFixedArray {
    /// Allocate a new ProtectedFixedArray of the given capacity, initialized with
    /// Smi::zero().
    #[inline]
    pub unsafe fn make<IsolateT: Copy>(isolate: *mut IsolateT, capacity: u32) -> Handle<Self>
    where
        TaggedArrayBaseProtectedFixedArray: Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>,
    {
        if capacity > Self::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result =
            trusted_cast::<Handle<Self>, Handle<Self>, Self, Self>(<TaggedArrayBaseProtectedFixedArray as Allocate<
                IsolateT,
                Self,
                { Self::MAP_ROOT_INDEX as u16 },
            >>::allocate(
                isolate,
                capacity,
                &raw mut no_gc,
                AllocationType::Trusted,
                AllocationHint::new(),
            ));
        memset_tagged_slot_base::<CompressedObjectSlot>(
            TaggedArrayBaseProtectedFixedArray::raw_field_of_first_element::<CompressedObjectSlot, TrustedCage>(
                result.deref().arrow() as *const TaggedArrayBaseProtectedFixedArray,
            )
            .base,
            TaggedMaybeObject::from_tagged_smi(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

pub trait Allocate<IsolateT, Derived, const N: u16>: Sized {
    unsafe fn allocate(
        isolate: *mut IsolateT,
        capacity: u32,
        no_gc_out: *mut optional<PerThreadAssertScopeEmpty<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<Derived>;
}

impl<Derived: Copy, ElementT_: Copy, Super: Copy, const N: u16> Allocate<Isolate, Derived, N>
    for TaggedArrayBase<Derived, ElementT_, Super>
where
    Derived: OffsetOfDataStart,
    Self: CapacityField,
{
    #[inline(always)]
    unsafe fn allocate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional<PerThreadAssertScopeEmpty<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<Derived> {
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
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut optional<PerThreadAssertScopeEmpty<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<Derived> {
        TaggedArrayBase::<Derived, ElementT_, Super>::allocate_local_isolate::<N>(
            isolate, capacity, no_gc_out, allocation, hint,
        )
    }
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::new((*this).capacity)
    }

    #[inline]
    pub unsafe fn capacity_with_relaxed_load_tag(
        this: *const Self,
        p1: RelaxedLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::from_move(AsAtomicImpl::<i32>::relaxed_load::<u32>(
            &raw const (*this).capacity,
        ))
    }

    /// The function returns an alias instead of uint32_t to incrementally convert
    /// callsites without missing any implicit casts.
    #[inline]
    pub unsafe fn length(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::new((*this).length)
    }

    #[inline]
    pub unsafe fn ulength(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> { Self::length(this) }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length = value; }
}

pub trait IsTheHole: Sized {
    unsafe fn is_the_hole(this: *mut Self, isolate: *mut Isolate, index: u32) -> bool;
}

impl FixedArray {
    /// For compatibility with FixedDoubleArray:
    /// TODO(jgruber): Only needed for FixedArrays used as JSObject elements.
    #[inline]
    pub unsafe fn is_the_hole(this: *mut Self, isolate: *mut Isolate, index: u32) -> bool {
        is_the_hole_object(<TaggedArrayBase<Self, Object>>::get(this as *const TaggedArrayBase<Self, Object>, index))
    }
}

impl IsTheHole for FixedArray {
    #[inline(always)]
    unsafe fn is_the_hole(this: *mut Self, isolate: *mut Isolate, index: u32) -> bool {
        FixedArray::is_the_hole(this, isolate, index)
    }
}

pub trait SetTheHole: Sized {
    unsafe fn set_the_hole(this: *mut Self, isolate: *mut Isolate, index: u32);
}

impl FixedArray {
    #[inline]
    pub unsafe fn set_the_hole(this: *mut Self, isolate: *mut Isolate, index: u32) {
        Self::set_the_hole_read_only_roots(this, ReadOnlyRoots::from_isolate(isolate), index);
    }
}

impl SetTheHole for FixedArray {
    #[inline(always)]
    unsafe fn set_the_hole(this: *mut Self, isolate: *mut Isolate, index: u32) {
        FixedArray::set_the_hole(this, isolate, index)
    }
}

impl FixedArray {
    #[inline]
    pub unsafe fn set_the_hole_read_only_roots(this: *mut Self, ro_roots: ReadOnlyRoots, index: u32) {
        <TaggedArrayBase<Self, Object>>::set_value(
            this as *mut TaggedArrayBase<Self, Object>,
            index,
            TaggedObject::from_tagged_impl(ro_roots.the_hole_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }
}

pub trait FillWithHoles: Sized {
    unsafe fn fill_with_holes(this: *mut Self, from: u32, to: u32);
}

impl FixedArray {
    /// TODO(jgruber): Only needed for FixedArrays used as JSObject elements.
    #[inline]
    pub unsafe fn fill_with_holes(this: *mut Self, from: u32, to: u32) {
        let roots = get_read_only_roots();
        for i in from..to {
            <TaggedArrayBase<Self, Object>>::set_value(
                this as *mut TaggedArrayBase<Self, Object>,
                i,
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
    }
}

impl FillWithHoles for FixedArray {
    #[inline(always)]
    unsafe fn fill_with_holes(this: *mut Self, from: u32, to: u32) { FixedArray::fill_with_holes(this, from, to) }
}

pub trait MoveElements: Sized {
    unsafe fn move_elements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: u32,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    );
}

impl FixedArray {
    /// TODO(jgruber): Only needed for FixedArrays used as JSObject elements.
    #[inline]
    pub unsafe fn move_elements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: u32,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        <TaggedArrayBase<Self, Object>>::move_elements(
            isolate,
            <Tagged<Self>>::from_ptr(this),
            dst_index,
            <Tagged<Self>>::from_ptr(this),
            src_index,
            len,
            mode,
        );
    }
}

impl MoveElements for FixedArray {
    #[inline(always)]
    unsafe fn move_elements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: u32,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        FixedArray::move_elements(this, isolate, dst_index, src_index, len, mode)
    }
}

impl FixedArray {
    #[inline]
    pub unsafe fn copy_elements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: u32,
        src: Tagged<Self>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        <TaggedArrayBase<Self, Object>>::copy_elements::<CompressedObjectSlot>(
            isolate,
            <Tagged<Self>>::from_ptr(this),
            dst_index,
            src,
            src_index,
            len,
            mode,
        );
    }

    #[inline]
    pub unsafe fn resize(
        isolate: *mut Isolate,
        xs: DirectHandle<Self>,
        new_capacity: u32,
        allocation: AllocationType,
        mode: WriteBarrierMode,
    ) -> Handle<Self> {
        let ys = Self::make_isolate(isolate, new_capacity, allocation, AllocationHint::new());
        let elements_to_copy = new_capacity.min(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(
            &mut <TaggedArrayBase<Self, Object>>::capacity(
                xs.arrow().arrow().arrow() as *const TaggedArrayBase<Self, Object>
            ),
        ));
        <TaggedArrayBase<Self, Object>>::copy_elements::<CompressedObjectSlot>(
            isolate,
            ys.deref(),
            0,
            xs.deref(),
            0,
            elements_to_copy,
            mode,
        );
        ys
    }
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn allocated_size(this: *const Self) -> i32 {
        // TODO(375937549): Convert to uint32_t.
        TaggedArrayBaseWeakArrayList::size_for(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(
            &mut Self::capacity_with_relaxed_load_tag(this, RELAXED_LOAD),
        ) as i32)
    }
}

impl WeakFixedArray {
    #[inline]
    pub unsafe fn make_isolate(
        isolate: *mut Isolate,
        capacity: u32,
        allocation: AllocationType,
        initial_value: MaybeDirectHandle<Object>,
    ) -> Handle<Self> {
        check_le!(capacity, c"capacity <= kMaxCapacity");
        if capacity == 0 {
            return Handle::from_handle::<ReadOnly<Self>>(RootsTable::empty_weak_fixed_array(Isolate::roots_table(
                isolate,
            )));
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result =
            cast::<Handle<Self>, Handle<Self>, Self, Self>(<TaggedArrayBase<Self, UnionHeapObject>>::allocate::<
                { Self::MAP_ROOT_INDEX as u16 },
            >(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        memset_tagged_slot_base::<CompressedMaybeObjectSlot>(<TaggedArrayBase<Self, UnionHeapObject>>::raw_field_of_first_element::<CompressedMaybeObjectSlot, MainCage>(result.deref().arrow() as *const TaggedArrayBase<Self, UnionHeapObject>).base, TaggedMaybeObject::from_tagged_object(if initial_value.is_null() { TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base) } else { initial_value.to_handle_checked().deref_object() }), capacity as usize);
        result
    }

    #[inline]
    pub unsafe fn make_local_isolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        allocation: AllocationType,
        initial_value: MaybeDirectHandle<Object>,
    ) -> Handle<Self> {
        check_le!(capacity, c"capacity <= kMaxCapacity");
        if capacity == 0 {
            return Handle::from_handle::<ReadOnly<Self>>(RootsTable::empty_weak_fixed_array(
                LocalIsolate::roots_table(isolate),
            ));
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result = cast::<Handle<Self>, Handle<Self>, Self, Self>(
            <TaggedArrayBase<Self, UnionHeapObject>>::allocate_local_isolate::<{ Self::MAP_ROOT_INDEX as u16 }>(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
        );
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        memset_tagged_slot_base::<CompressedMaybeObjectSlot>(<TaggedArrayBase<Self, UnionHeapObject>>::raw_field_of_first_element::<CompressedMaybeObjectSlot, MainCage>(result.deref().arrow() as *const TaggedArrayBase<Self, UnionHeapObject>).base, TaggedMaybeObject::from_tagged_object(if initial_value.is_null() { TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base) } else { initial_value.to_handle_checked().deref_object() }), capacity as usize);
        result
    }
}

impl WeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn make(
        isolate: *mut Isolate,
        capacity: u32,
        allocation: AllocationType,
        initial_value: MaybeDirectHandle<Object>,
    ) -> Handle<Self> {
        check_le!(capacity, c"capacity <= kMaxCapacity");
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result =
            cast::<Handle<Self>, Handle<Self>, Self, Self>(<TaggedArrayBase<Self, UnionHeapObject>>::allocate::<
                { Self::MAP_ROOT_INDEX as u16 },
            >(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        memset_tagged_slot_base::<CompressedMaybeObjectSlot>(<TaggedArrayBase<Self, UnionHeapObject>>::raw_field_of_first_element::<CompressedMaybeObjectSlot, MainCage>(result.deref().arrow() as *const TaggedArrayBase<Self, UnionHeapObject>).base, TaggedMaybeObject::from_tagged_object(if initial_value.is_null() { TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base) } else { initial_value.to_handle_checked().deref_object() }), capacity as usize);
        result
    }
}

impl TrustedWeakFixedArray {
    #[inline]
    pub unsafe fn make<IsolateT: Copy>(isolate: *mut IsolateT, capacity: u32) -> Handle<Self>
    where
        TaggedArrayBaseTrustedWeakFixedArray: Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>,
    {
        if capacity > TrustedFixedArray::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result = trusted_cast::<Handle<Self>, Handle<Self>, Self, Self>(<TaggedArrayBaseTrustedWeakFixedArray as Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>>::allocate(isolate, capacity, &raw mut no_gc, AllocationType::Trusted, AllocationHint::new()));
        memset_tagged_slot_base::<CompressedMaybeObjectSlot>(
            TaggedArrayBaseTrustedWeakFixedArray::raw_field_of_first_element::<CompressedMaybeObjectSlot, MainCage>(
                result.deref().arrow() as *const TaggedArrayBaseTrustedWeakFixedArray,
            )
            .base,
            TaggedMaybeObject::from_tagged_smi(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl ProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn make<IsolateT: Copy>(isolate: *mut IsolateT, capacity: u32) -> Handle<Self>
    where
        TaggedArrayBaseProtectedWeakFixedArray: Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>,
    {
        if capacity > TrustedFixedArray::MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result = trusted_cast::<Handle<Self>, Handle<Self>, Self, Self>(<TaggedArrayBaseProtectedWeakFixedArray as Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>>::allocate(isolate, capacity, &raw mut no_gc, AllocationType::Trusted, AllocationHint::new()));
        memset_tagged_slot_base::<CompressedMaybeObjectSlot>(TaggedArrayBaseProtectedWeakFixedArray::raw_field_of_first_element::<CompressedMaybeObjectSlot, TrustedCage>(result.deref().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray).base, TaggedMaybeObject::from_tagged_smi(Smi::zero()), capacity as usize);
        result
    }
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> TaggedMaybeObject {
        TaggedArrayBaseWeakArrayList::get_u32_2(this as *const TaggedArrayBaseWeakArrayList, index)
    }

    /// Set the element at index to obj. The underlying array must be large enough.
    /// If you need to grow the WeakArrayList, use the static add_to_end() method
    /// instead.
    #[inline]
    pub unsafe fn set_maybe_object(this: *mut Self, index: u32, value: TaggedMaybeObject, mode: WriteBarrierMode) {
        TaggedArrayBaseWeakArrayList::set_maybe_object(
            this as *mut TaggedArrayBaseWeakArrayList,
            index,
            value,
            RELAXED_STORE,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: TaggedSmi) {
        Self::set_maybe_object(
            this,
            index,
            TaggedMaybeObject::from_tagged_smi(value),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn copy_elements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: u32,
        src: Tagged<Self>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        TaggedArrayBaseWeakArrayList::copy_elements::<CompressedMaybeObjectSlot>(
            isolate,
            <Tagged<Self>>::from_ptr(this),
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
    pub unsafe fn next(this: *mut Self) -> TaggedHeapObject {
        if !(*this).array.base.is_null() {
            let array_len =
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length((*this).array.arrow()));
            while (*this).index < array_len {
                let item = WeakArrayList::get((*this).array.arrow(), {
                    let v = (*this).index;
                    (*this).index = v.wrapping_add(1);
                    v
                });
                if !item.base.is_cleared() {
                    return item.base.get_heap_object_assume_weak();
                }
            }
            (*this).array = <Tagged<WeakArrayList>>::new();
        }
        TaggedHeapObject::new()
    }
}

impl ArrayList {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length as i32 }

    /// The function returns an alias instead of uint32_t to force conversion at
    /// the callsites without missing any implicit casts.
    #[inline]
    pub unsafe fn ulength(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::from_move(Self::length(this) as u32)
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length = value; }
}

pub trait Make<IsolateT>: Sized {
    unsafe fn make(isolate: *mut IsolateT, capacity: u32, allocation: AllocationType) -> DirectHandle<ArrayList>;
}

impl ArrayList {
    #[inline]
    pub unsafe fn make_isolate(isolate: *mut Isolate, capacity: u32, allocation: AllocationType) -> DirectHandle<Self> {
        if capacity == 0 {
            return DirectHandle::from_handle_read_only(RootsTable::empty_array_list(Isolate::roots_table(isolate)));
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result = DirectHandle::<Self>::from_handle(cast::<Handle<Self>, Handle<Self>, Self, Self>(
            TaggedArrayBaseArrayList::allocate::<{ Self::MAP_ROOT_INDEX as u16 }>(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
        ));
        Self::set_length(result.arrow().arrow().arrow(), 0);
        let roots = ReadOnlyRoots::from_isolate(isolate);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            TaggedArrayBaseArrayList::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                result.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList,
            )
            .base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn make_local_isolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        if capacity == 0 {
            return DirectHandle::from_handle_read_only(RootsTable::empty_array_list(LocalIsolate::roots_table(
                isolate,
            )));
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result = DirectHandle::<Self>::from_handle(cast::<Handle<Self>, Handle<Self>, Self, Self>(
            TaggedArrayBaseArrayList::allocate_local_isolate::<{ Self::MAP_ROOT_INDEX as u16 }>(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
        ));
        Self::set_length(result.arrow().arrow().arrow(), 0);
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            TaggedArrayBaseArrayList::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                result.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList,
            )
            .base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            capacity as usize,
        );
        result
    }
}

impl Make<Isolate> for ArrayList {
    #[inline(always)]
    unsafe fn make(isolate: *mut Isolate, capacity: u32, allocation: AllocationType) -> DirectHandle<ArrayList> {
        ArrayList::make_isolate(isolate, capacity, allocation)
    }
}

impl Make<LocalIsolate> for ArrayList {
    #[inline(always)]
    unsafe fn make(isolate: *mut LocalIsolate, capacity: u32, allocation: AllocationType) -> DirectHandle<ArrayList> {
        ArrayList::make_local_isolate(isolate, capacity, allocation)
    }
}

impl FixedArray {
    pub unsafe fn grow_direct_handle(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        index: u32,
    ) -> DirectHandle<Self> {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            array.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        if index >= len {
            let new_capacity = <TaggedArrayBase<Self, Object>>::new_capacity_for_index(index, len);
            array = DirectHandle::<Self>::from_handle(cast::<Handle<Self>, Handle<Self>, Self, Self>(Self::resize(
                isolate,
                array,
                new_capacity,
                AllocationType::Young,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            )));
            // TODO(jgruber): This is somewhat subtle - other FixedArray methods
            // use `undefined` as a filler. Make this more explicit.
            Self::fill_with_holes(array.arrow().arrow().arrow(), len, new_capacity);
        }
        array
    }

    pub unsafe fn grow_handle(isolate: *mut Isolate, mut array: Handle<Self>, index: u32) -> Handle<Self> {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            array.arrow().arrow() as *const FixedArrayBase
        ));
        if index >= len {
            let new_capacity = <TaggedArrayBase<Self, Object>>::new_capacity_for_index(index, len);
            array = cast::<Handle<Self>, Handle<Self>, Self, Self>(Self::resize(
                isolate,
                DirectHandle::<Self>::from_handle(array),
                new_capacity,
                AllocationType::Young,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            ));
            // TODO(jgruber): This is somewhat subtle - other FixedArray methods
            // use `undefined` as a filler. Make this more explicit.
            Self::fill_with_holes(array.arrow().arrow(), len, new_capacity);
        }
        array
    }

    /// Return a grown copy if the index is bigger than the array's length.
    pub unsafe fn set_and_grow_direct_handle(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        index: u32,
        value: DirectHandle<Object>,
    ) -> DirectHandle<Self> {
        array = Self::grow_direct_handle(isolate, array, index);
        <TaggedArrayBase<Self, Object>>::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<Self, Object>,
            index,
            value.deref_object(),
            DEFAULT_MODE,
        );
        array
    }

    pub unsafe fn set_and_grow_handle(
        isolate: *mut Isolate,
        mut array: Handle<Self>,
        index: u32,
        value: DirectHandle<Object>,
    ) -> Handle<Self> {
        array = Self::grow_handle(isolate, array, index);
        <TaggedArrayBase<Self, Object>>::set_value(
            array.arrow().arrow() as *mut TaggedArrayBase<Self, Object>,
            index,
            value.deref_object(),
            DEFAULT_MODE,
        );
        array
    }

    pub unsafe fn set_and_grow_smi_direct_handle(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        index: u32,
        value: TaggedSmi,
    ) -> DirectHandle<Self> {
        array = Self::grow_direct_handle(isolate, array, index);
        <TaggedArrayBase<Self, Object>>::set(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<Self, Object>,
            index,
            value,
        );
        array
    }

    pub unsafe fn set_and_grow_smi_handle(
        isolate: *mut Isolate,
        mut array: Handle<Self>,
        index: u32,
        value: TaggedSmi,
    ) -> Handle<Self> {
        array = Self::grow_handle(isolate, array, index);
        <TaggedArrayBase<Self, Object>>::set(array.arrow().arrow() as *mut TaggedArrayBase<Self, Object>, index, value);
        array
    }

    pub unsafe fn right_trim(this: *mut Self, isolate: *mut Isolate, new_capacity: u32) {
        <TaggedArrayBase<Self, Object>>::right_trim(this as *mut TaggedArrayBase<Self, Object>, isolate, new_capacity);
    }

    /// Right-trims the array, and canonicalizes length 0 to empty_fixed_array.
    pub unsafe fn right_trim_or_empty_direct_handle(
        isolate: *mut Isolate,
        array: DirectHandle<Self>,
        new_length: u32,
    ) -> DirectHandle<Self> {
        if new_length == 0 {
            return DirectHandle::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
        }
        Self::right_trim(array.arrow().arrow().arrow(), isolate, new_length);
        array
    }

    pub unsafe fn right_trim_or_empty_handle(
        isolate: *mut Isolate,
        array: Handle<Self>,
        new_length: u32,
    ) -> Handle<Self> {
        if new_length == 0 {
            return FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
        }
        Self::right_trim(array.arrow().arrow(), isolate, new_length);
        array
    }
}

impl ArrayList {
    pub unsafe fn add(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        obj: TaggedSmi,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::ulength(array.arrow().arrow().arrow()));
        let new_length = length.wrapping_add(1);
        array = Self::ensure_space(isolate, array, new_length, allocation);
        TaggedArrayBaseArrayList::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBaseArrayList,
            length,
            TaggedObject::from_tagged_impl(obj.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Self::set_length(array.arrow().arrow().arrow(), new_length);
        array
    }

    pub unsafe fn add_object(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        obj: DirectHandle<Object>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::ulength(array.arrow().arrow().arrow()));
        let new_length = length.wrapping_add(1);
        array = Self::ensure_space(isolate, array, new_length, allocation);
        TaggedArrayBaseArrayList::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBaseArrayList,
            length,
            obj.deref_object(),
            DEFAULT_MODE,
        );
        Self::set_length(array.arrow().arrow().arrow(), new_length);
        array
    }

    pub unsafe fn add_object_object(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        obj0: DirectHandle<Object>,
        obj1: DirectHandle<Object>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::ulength(array.arrow().arrow().arrow()));
        let new_length = length.wrapping_add(2);
        array = Self::ensure_space(isolate, array, new_length, allocation);
        TaggedArrayBaseArrayList::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBaseArrayList,
            length,
            obj0.deref_object(),
            DEFAULT_MODE,
        );
        TaggedArrayBaseArrayList::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBaseArrayList,
            length.wrapping_add(1),
            obj1.deref_object(),
            DEFAULT_MODE,
        );
        Self::set_length(array.arrow().arrow().arrow(), new_length);
        array
    }

    pub unsafe fn to_fixed_array(
        isolate: *mut Isolate,
        array: DirectHandle<Self>,
        allocation: AllocationType,
    ) -> DirectHandle<FixedArray> {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::ulength(array.arrow().arrow().arrow()));
        if length == 0 {
            return DirectHandle::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
        }
        let result = DirectHandle::<FixedArray>::from_handle(FixedArray::make_isolate(
            isolate,
            length,
            allocation,
            AllocationHint::new(),
        ));
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, result.arrow().arrow().arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        let dst_slot = <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
            result.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0,
        );
        let src_slot = TaggedArrayBaseArrayList::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
            array.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList,
            0,
        );
        Heap::copy_range::<CompressedObjectSlot>(
            Isolate::heap(isolate),
            result.deref().base,
            dst_slot,
            src_slot,
            length,
            WriteBarrierModeScope::deref(&raw mut mode),
        );
        result
    }

    /// Right-trim the array.
    /// Invariant: 0 < new_length <= length()
    pub unsafe fn right_trim(this: *mut Self, isolate: *mut Isolate, new_capacity: u32) {
        TaggedArrayBaseArrayList::right_trim(this as *mut TaggedArrayBaseArrayList, isolate, new_capacity);
        if new_capacity < *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::ulength(this)) {
            Self::set_length(this, new_capacity);
        }
    }

    pub unsafe fn ensure_space(
        isolate: *mut Isolate,
        array: DirectHandle<Self>,
        length: u32,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let old_capacity = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TaggedArrayBaseArrayList::capacity(
            array.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList,
        ));
        if old_capacity >= length {
            return array;
        }
        let old_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::ulength(array.arrow().arrow().arrow()));
        // Ensure calculation matches CodeStubAssembler::array_list_ensure_space.
        let new_capacity = length.wrapping_add((length / 2).max(2));
        let new_array = Self::make_isolate(isolate, new_capacity, allocation);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        Self::set_length(new_array.arrow().arrow().arrow(), old_length);
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, new_array.arrow().arrow().arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBaseArrayList::copy_elements::<CompressedObjectSlot>(
            isolate,
            new_array.deref(),
            0,
            array.deref(),
            0,
            old_length,
            WriteBarrierModeScope::deref(&raw mut mode),
        );
        new_array
    }
}

impl WeakArrayList {
    pub unsafe fn add_to_end(
        isolate: *mut Isolate,
        mut array: Handle<Self>,
        value: MaybeObjectDirectHandle,
    ) -> Handle<Self> {
        let mut length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::length(array.arrow().arrow()));
        array = Self::ensure_space(isolate, array, length.wrapping_add(1), AllocationType::Young);
        let raw = array.deref();
        // Reload length; GC might have removed elements from the array.
        length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::length(raw.arrow()));
        Self::set_maybe_object(raw.arrow(), length, value.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Self::set_length(raw.arrow(), length.wrapping_add(1));
        array
    }

    pub unsafe fn add_to_end_with_value2(
        isolate: *mut Isolate,
        mut array: Handle<Self>,
        value1: MaybeObjectDirectHandle,
        value2: TaggedSmi,
    ) -> Handle<Self> {
        let mut length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::length(array.arrow().arrow()));
        array = Self::ensure_space(isolate, array, length.wrapping_add(2), AllocationType::Young);
        let raw = array.deref();
        // Reload length; GC might have removed elements from the array.
        length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::length(array.arrow().arrow()));
        Self::set_maybe_object(raw.arrow(), length, value1.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Self::set(raw.arrow(), length.wrapping_add(1), value2);
        Self::set_length(raw.arrow(), length.wrapping_add(2));
        array
    }

    /// Appends an element to the array and possibly compacts and shrinks live weak
    /// references to the start of the collection. Only use this method when
    /// indices to elements can change.
    pub unsafe fn append(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        value: MaybeObjectDirectHandle,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let raw = array.deref();
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::length(raw.arrow()));
        if length < *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::capacity(raw.arrow())) {
            Self::set_maybe_object(raw.arrow(), length, value.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            Self::set_length(raw.arrow(), length + 1);
            return array;
        }
        // Not enough space in the array left, either grow, shrink or
        // compact the array.
        let new_length = Self::count_live_elements(raw.arrow()).wrapping_add(1);
        let shrink = new_length < length / 4;
        let grow = 3 * (length / 4) < new_length;
        if shrink || grow {
            // Grow or shrink array and compact out-of-place.
            let new_capacity = Self::capacity_for_length(new_length);
            array = Factory::compact_weak_array_list(Isolate::factory(isolate), array, new_capacity, allocation);
        } else {
            // Perform compaction in the current array.
            Self::compact(array.arrow().arrow().arrow(), isolate);
        }
        // Now append value to the array, there should always be enough space now.
        let raw = array.deref();
        // Reload length, allocation might have killed some weak refs.
        let index = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::length(raw.arrow()));
        Self::set_maybe_object(raw.arrow(), index, value.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Self::set_length(raw.arrow(), index.wrapping_add(1));
        array
    }

    pub unsafe fn compact(this: *mut Self, isolate: *mut Isolate) {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::length(this));
        let mut new_length: u32 = 0;
        for i in 0..length {
            let value = Self::get(this, i);
            if !value.base.is_cleared() {
                if new_length != i {
                    Self::set_maybe_object(this, new_length, value, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                }
                new_length = new_length.wrapping_add(1);
            }
        }
        Self::set_length(this, new_length);
    }

    pub unsafe fn is_full(this: *const Self) -> bool {
        eq_2::<HeapObjectSizeTag>(Self::length(this), Self::capacity(this))
    }

    pub unsafe fn ensure_space(
        isolate: *mut Isolate,
        mut array: Handle<Self>,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<Self> {
        let capacity = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::capacity(array.arrow().arrow()));
        if capacity < length {
            let grow_by = Self::capacity_for_length(length).wrapping_sub(capacity);
            array = Factory::copy_weak_array_list_and_grow(
                Isolate::factory(isolate),
                DirectHandle::<Self>::from_handle(array),
                grow_by,
                allocation,
            );
        }
        array
    }

    /// Returns the number of non-cleaned weak references in the array.
    pub unsafe fn count_live_weak_references(this: *const Self) -> u32 {
        let mut live_weak_references: u32 = 0;
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::length(this));
        for i in 0..len {
            if Self::get(this, i).base.is_weak() {
                live_weak_references = live_weak_references.wrapping_add(1);
            }
        }
        live_weak_references
    }

    /// Returns the number of non-cleaned elements in the array.
    pub unsafe fn count_live_elements(this: *const Self) -> u32 {
        let mut non_cleared_objects: u32 = 0;
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::length(this));
        for i in 0..len {
            if !Self::get(this, i).base.is_cleared() {
                non_cleared_objects = non_cleared_objects.wrapping_add(1);
            }
        }
        non_cleared_objects
    }

    pub unsafe fn remove_one(this: *mut Self, value: MaybeObjectDirectHandle) -> bool {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::length(this));
        let last_index = (len as i32).wrapping_sub(1);
        // Optimize for the most recently added element to be removed again.
        let cleared_value = maybe_object::cleared_value();
        let mut i = last_index;
        while i >= 0 {
            'next: {
                if Self::get(this, i as u32).base.ne(value.deref().base) {
                    break 'next;
                }
                // Move the last element into this slot (or no-op, if this is the last
                // slot).
                Self::set_maybe_object(
                    this,
                    i as u32,
                    Self::get(this, last_index as u32),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                Self::set_maybe_object(
                    this,
                    last_index as u32,
                    TaggedMaybeObject::from_tagged_cleared_weak_value(cleared_value),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                Self::set_length(this, last_index as u32);
                return true;
            }
            i -= 1;
        }
        false
    }

    pub unsafe fn contains(this: *mut Self, value: TaggedMaybeObject) -> bool {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut Self::length(this));
        for i in 0..len {
            if Self::get(this, i).base.eq(value.base) {
                return true;
            }
        }
        false
    }
}
