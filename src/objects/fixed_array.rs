// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-array-inl.h, src/objects/fixed-array.cc, src/objects/fixed-array.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, AllocationType, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, allocation_type,
    kAcquireLoad, kMaxRegularHeapObjectSize, kRelaxedLoad, kRelaxedStore, kTaggedAligned, kTaggedSize, kUInt32Size,
};
use crate::src::copies::base::logging::{CmpGTImpl_u32_i32, CmpLEImpl_u32_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, handle_T_LocalIsolate_ptr_77, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::json::json_parser::JsonParser_BuildJsonArray_Lambda_1043;
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::casting::{
    Cast_569, internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_TrustedCast_T_SourceLocation_390_77a4d, internal_UncheckedCast_Tagged_HeapObject_244_eea31,
};
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::contexts::{Context, ScriptContextTable};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase, kMaxFixedArrayCapacity};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::maybe_object::ClearedValue;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsTheHole;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    ReadOnly, Tagged_8d14, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi,
    Tagged_Union_Smi_TrustedObject, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    TaggedMember_0f9b, TaggedMember_Context, TaggedMember_FeedbackCell, TaggedMember_MaybeObject, TaggedMember_Object,
    TaggedMember_Smi, TaggedMember_b24f,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{MaybeObject, Union_Smi_5528, internal_Union_e13b5};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots, RootIndex, RootsTable, root_index};
use rt::offset_of;

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    // Index is never supposed to be negative.
    // See https://crbug.com/441221573.

    #[inline]
    pub unsafe fn internal_get_u32_const_0ad11(this: *const Self, index: u32) -> Tagged_Object {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::internal_Relaxed_Load_const_40312(
            (ArrayList::objects_const(Self::derived_const(this)) as *const TaggedMember_Object).offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn internal_set_u32_Tagged_Object_WriteBarrierMode_3f38a(
        this: *mut Self,
        index: u32,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::Relaxed_Store_Tagged_Object(
            (ArrayList::objects(Self::derived(this)) as *mut TaggedMember_Object).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn CopyElements(
        isolate: *mut Isolate,
        dst: internal_Tagged_c3d49<ArrayList, Tagged_HeapObject>,
        dst_index: u32,
        src: internal_Tagged_c3d49<ArrayList, Tagged_HeapObject>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ArrayList::objects(dst.op_arrow()) as *mut TaggedMember_Object).offset(dst_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        let src_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ArrayList::objects(src.op_arrow()) as *mut TaggedMember_Object).offset(src_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        Heap::CopyRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }

    /// Right-trim the array.
    /// Invariant: 0 < new_length <= length()
    #[inline]
    pub unsafe fn internal_RightTrim_Isolate_ptr_u32_bb9c1(this: *mut Self, isolate: *mut Isolate, new_capacity: u32) {
        let old_capacity =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::internal_capacity_const_1ebd6(this));
        // Due to possible canonicalization.
        let _cmp = CmpGTImpl_u32_i32(new_capacity, 0);
        rt::check!(_cmp, V8_Fatal, c"new_capacity > 0");
        let _cmp = CmpLEImpl_u32_u32(new_capacity, old_capacity);
        rt::check!(_cmp, V8_Fatal, c"new_capacity <= old_capacity");
        if new_capacity == old_capacity {
            return;
        }
        Heap::RightTrimArray_ArrayList(
            Isolate::heap(isolate),
            Cast_569::<Self, ArrayList>(this, SourceLocation::CurrentIfDebug()),
            new_capacity,
            old_capacity,
        );
    }

    /// Due to right-trimming (which creates a filler object before publishing the
    /// length through a release-store, see Heap::RightTrimArray), concurrent
    /// visitors need to read the length with acquire semantics.
    #[inline]
    pub unsafe fn internal_AllocatedSize_const_b3b4b(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_49a29(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_ebd6c(this, kAcquireLoad),
        ) as i32)
    }

    /// Gives access to raw memory which stores the array's data.
    #[inline]
    pub unsafe fn internal_RawFieldOfFirstElement_const_4d484(this: *const Self) -> CompressedObjectSlot {
        Self::internal_RawFieldOfElementAt_u32_const_f4f07(this, 0)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfElementAt_u32_const_f4f07(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ArrayList::objects_const(Self::derived_const(this)) as *const TaggedMember_Object).offset(index as isize)
                as *const TaggedImpl<0, u32>,
        )
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_f3970(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<ArrayList> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ArrayList>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_49a29(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(ArrayList::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_23924(xs.op_arrow() as *mut Self, capacity);
        internal_handle_T_Isolate_ptr_72_3c72b::<ArrayList>(xs, isolate)
    }

    pub unsafe fn internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_37a80(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<ArrayList> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ArrayList>(FactoryBase::<LocalFactory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_5e139(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, Self::internal_SizeFor_i32_49a29(capacity as i32), allocation, hint, kTaggedAligned));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(ArrayList::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_23924(xs.op_arrow() as *mut Self, capacity);
        handle_T_LocalIsolate_ptr_77::<ArrayList>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_59e6b(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).capacity_
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_bb39e(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).capacity_
    }

    #[inline]
    pub unsafe fn internal_capacity_const_1ebd6(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_feac3(*Self::internal_capacity_field_const_bb39e(this))
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_ebd6c(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_bb39e(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_23924(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_59e6b(this) = value;
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_ReleaseStoreTag_b62e3(this: *mut Self, value: u32, p2: ReleaseStoreTag) {
        AsAtomicImpl::<i32>::Release_Store_u32(Self::internal_capacity_field_59e6b(this), value);
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_49a29(capacity: i32) -> i32 {
        ArrayList::OffsetOfDataStart_ArrayList().wrapping_add(capacity.wrapping_mul(kElementSize))
    }
}

impl TaggedArrayBase_ebc1 {
    #[inline]
    pub unsafe fn internal_get_u32_const_9340b(
        this: *const Self,
        index: u32,
    ) -> internal_Tagged_c3d49<FeedbackCell, Tagged_HeapObject> {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_FeedbackCell::internal_Relaxed_Load_const_4fbeb(
            (ClosureFeedbackCellArray::objects_const(Self::derived_const(this)) as *const TaggedMember_FeedbackCell)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_Tagged_FeedbackCell(
        this: *mut Self,
        index: u32,
        value: internal_Tagged_c3d49<FeedbackCell, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_FeedbackCell::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_c13ad(
            (ClosureFeedbackCellArray::objects(Self::derived(this)) as *mut TaggedMember_FeedbackCell)
                .offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_AllocatedSize_const_754bd(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_372f8(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_bd2c2(this, kAcquireLoad),
        ) as i32)
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_0b593(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<ClosureFeedbackCellArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ClosureFeedbackCellArray>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_372f8(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(ClosureFeedbackCellArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_22e49(xs.op_arrow() as *mut Self, capacity);
        internal_handle_T_Isolate_ptr_72_3c72b::<ClosureFeedbackCellArray>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_d6cfc(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_2d294(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_bd2c2(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_2d294(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_22e49(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_d6cfc(this) = value;
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_372f8(capacity: i32) -> i32 {
        ClosureFeedbackCellArray::OffsetOfDataStart_ClosureFeedbackCellArray()
            .wrapping_add(capacity.wrapping_mul(kElementSize))
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn internal_get_u32_const_e54c5(this: *const Self, index: u32) -> Tagged_Object {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::internal_Relaxed_Load_const_40312(
            (FixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_Object).offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn get_RelaxedLoadTag(this: *const Self, index: u32, p2: RelaxedLoadTag) -> Tagged_Object {
        TaggedMember_Object::internal_Relaxed_Load_const_40312(
            (FixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_Object).offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn internal_get_u32_AcquireLoadTag_const_c5658(
        this: *const Self,
        index: u32,
        p2: AcquireLoadTag,
    ) -> Tagged_Object {
        TaggedMember_Object::internal_Acquire_Load_const_917a3(
            (FixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_Object).offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        this: *mut Self,
        index: u32,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::Relaxed_Store_Tagged_Object(
            (FixedArray::objects(Self::derived(this)) as *mut TaggedMember_Object).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        this: *mut Self,
        index: u32,
        value: Tagged_Smi,
    ) {
        Self::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            this,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            SKIP_WRITE_BARRIER,
        );
    }

    /// Move vs. Copy behaves like memmove vs. memcpy: for Move, the memory
    /// regions may overlap, for Copy they must not overlap.
    #[inline]
    pub unsafe fn MoveElements(
        isolate: *mut Isolate,
        dst: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        dst_index: u32,
        src: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (FixedArray::objects(dst.op_arrow()) as *mut TaggedMember_Object).offset(dst_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        let src_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (FixedArray::objects(src.op_arrow()) as *mut TaggedMember_Object).offset(src_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        Heap::MoveRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn CopyElements_Tagged_FixedArray(
        isolate: *mut Isolate,
        dst: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        dst_index: u32,
        src: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (FixedArray::objects(dst.op_arrow()) as *mut TaggedMember_Object).offset(dst_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        let src_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (FixedArray::objects(src.op_arrow()) as *mut TaggedMember_Object).offset(src_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        Heap::CopyRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn internal_RightTrim_Isolate_ptr_u32_a94f7(this: *mut Self, isolate: *mut Isolate, new_capacity: u32) {
        let old_capacity =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::internal_capacity_const_21945(this));
        // Due to possible canonicalization.
        let _cmp = CmpGTImpl_u32_i32(new_capacity, 0);
        rt::check!(_cmp, V8_Fatal, c"new_capacity > 0");
        let _cmp = CmpLEImpl_u32_u32(new_capacity, old_capacity);
        rt::check!(_cmp, V8_Fatal, c"new_capacity <= old_capacity");
        if new_capacity == old_capacity {
            return;
        }
        Heap::RightTrimArray_FixedArray(
            Isolate::heap(isolate),
            Cast_569::<Self, FixedArray>(this, SourceLocation::CurrentIfDebug()),
            new_capacity,
            old_capacity,
        );
    }

    #[inline]
    pub unsafe fn internal_AllocatedSize_const_bf2c7(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_c090c(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_20679(this, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfFirstElement_const_04709(this: *const Self) -> CompressedObjectSlot {
        Self::internal_RawFieldOfElementAt_u32_const_0861e(this, 0)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfElementAt_u32_const_0861e(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (FixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_Object).offset(index as isize)
                as *const TaggedImpl<0, u32>,
        )
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_62a80(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<FixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<FixedArray>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_c090c(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(FixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_00a75(xs.op_arrow() as *mut Self, capacity);
        internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(xs, isolate)
    }

    pub unsafe fn internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_16159(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<FixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<FixedArray>(FactoryBase::<LocalFactory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_5e139(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, Self::internal_SizeFor_i32_c090c(capacity as i32), allocation, hint, kTaggedAligned));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(FixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_00a75(xs.op_arrow() as *mut Self, capacity);
        handle_T_LocalIsolate_ptr_77::<FixedArray>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_5c477(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_9a48c(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_const_21945(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_feac3(*Self::internal_capacity_field_const_9a48c(this))
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_20679(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_9a48c(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_00a75(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_5c477(this) = value;
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_ReleaseStoreTag_1a95f(this: *mut Self, value: u32, p2: ReleaseStoreTag) {
        AsAtomicImpl::<i32>::Release_Store_u32(Self::internal_capacity_field_5c477(this), value);
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_c090c(capacity: i32) -> i32 {
        FixedArray::OffsetOfDataStart_FixedArray().wrapping_add(capacity.wrapping_mul(kElementSize))
    }

    #[inline]
    pub unsafe fn internal_OffsetOfElementAt_i32_c9049(index: i32) -> i32 { Self::internal_SizeFor_i32_c090c(index) }
}

impl TaggedArrayBase_bc34 {
    #[inline]
    pub unsafe fn internal_get_u32_const_e474e(this: *const Self, index: u32) -> Tagged_Object {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::internal_Relaxed_Load_const_40312(
            (ObjectBoilerplateDescription::objects_const(Self::derived_const(this)) as *const TaggedMember_Object)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn internal_set_u32_Tagged_Object_WriteBarrierMode_06527(
        this: *mut Self,
        index: u32,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::Relaxed_Store_Tagged_Object(
            (ObjectBoilerplateDescription::objects(Self::derived(this)) as *mut TaggedMember_Object)
                .offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_AllocatedSize_const_fa86d(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_03145(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_0ca0b(this, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfFirstElement_const_0d451(this: *const Self) -> CompressedObjectSlot {
        Self::internal_RawFieldOfElementAt_u32_const_b9abf(this, 0)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfElementAt_u32_const_b9abf(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ObjectBoilerplateDescription::objects_const(Self::derived_const(this)) as *const TaggedMember_Object)
                .offset(index as isize) as *const TaggedImpl<0, u32>,
        )
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_1daf7(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<ObjectBoilerplateDescription> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ObjectBoilerplateDescription>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_03145(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(ObjectBoilerplateDescription::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_9c894(xs.op_arrow() as *mut Self, capacity);
        internal_handle_T_Isolate_ptr_72_3c72b::<ObjectBoilerplateDescription>(xs, isolate)
    }

    pub unsafe fn internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_3635b(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<ObjectBoilerplateDescription> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ObjectBoilerplateDescription>(FactoryBase::<LocalFactory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_5e139(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, Self::internal_SizeFor_i32_03145(capacity as i32), allocation, hint, kTaggedAligned));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(ObjectBoilerplateDescription::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_9c894(xs.op_arrow() as *mut Self, capacity);
        handle_T_LocalIsolate_ptr_77::<ObjectBoilerplateDescription>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_0c6b0(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_70305(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_const_fcddd(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_feac3(*Self::internal_capacity_field_const_70305(this))
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_0ca0b(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_70305(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_9c894(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_0c6b0(this) = value;
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_03145(capacity: i32) -> i32 {
        ObjectBoilerplateDescription::OffsetOfDataStart_ObjectBoilerplateDescription()
            .wrapping_add(capacity.wrapping_mul(kElementSize))
    }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn internal_get_u32_const_c2ed7(this: *const Self, index: u32) -> Tagged_Union_Smi_TrustedObject {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_b24f::internal_Relaxed_Load_const_d7d61(
            (ProtectedFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_b24f)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_Tagged_Union_Smi_TrustedObject(
        this: *mut Self,
        index: u32,
        value: Tagged_Union_Smi_TrustedObject,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_b24f::Relaxed_Store_Tagged_Union_Smi_TrustedObject(
            (ProtectedFixedArray::objects(Self::derived(this)) as *mut TaggedMember_b24f).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_85c2(this: *mut Self, index: u32, value: Tagged_Smi) {
        Self::set_Tagged_Union_Smi_TrustedObject(
            this,
            index,
            Tagged_Union_Smi_TrustedObject::internal_new_Tagged_Smi_674_36c61(value),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn internal_AllocatedSize_const_c1893(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_c33a5(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_6802d(this, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfFirstElement_const_2ec4d(this: *const Self) -> CompressedObjectSlot {
        Self::internal_RawFieldOfElementAt_u32_const_bed74(this, 0)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfElementAt_u32_const_bed74(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ProtectedFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_b24f)
                .offset(index as isize) as *const TaggedImpl<0, u32>,
        )
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_ffc90(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<ProtectedFixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ProtectedFixedArray>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_c33a5(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(ProtectedFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_83588(xs.op_arrow() as *mut Self, capacity);
        internal_handle_T_Isolate_ptr_72_3c72b::<ProtectedFixedArray>(xs, isolate)
    }

    pub unsafe fn internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_0c868(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<ProtectedFixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ProtectedFixedArray>(FactoryBase::<LocalFactory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_5e139(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, Self::internal_SizeFor_i32_c33a5(capacity as i32), allocation, hint, kTaggedAligned));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(ProtectedFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_83588(xs.op_arrow() as *mut Self, capacity);
        handle_T_LocalIsolate_ptr_77::<ProtectedFixedArray>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_21904(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_a1b75(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_6802d(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_a1b75(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_83588(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_21904(this) = value;
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_c33a5(capacity: i32) -> i32 {
        ProtectedFixedArray::OffsetOfDataStart_ProtectedFixedArray().wrapping_add(capacity.wrapping_mul(kElementSize))
    }

    #[inline]
    pub unsafe fn internal_OffsetOfElementAt_i32_9ffee(index: i32) -> i32 { Self::internal_SizeFor_i32_c33a5(index) }
}

impl TaggedArrayBase_0a70 {
    #[inline]
    pub unsafe fn internal_get_u32_const_1d3fa(this: *const Self, index: u32) -> Tagged_8d14 {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_0f9b::internal_Relaxed_Load_const_10d09(
            (ProtectedWeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_0f9b)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_Tagged_8d14(this: *mut Self, index: u32, value: Tagged_8d14, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_0f9b::Relaxed_Store_Tagged_8d14(
            (ProtectedWeakFixedArray::objects(Self::derived(this)) as *mut TaggedMember_0f9b).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_536f(this: *mut Self, index: u32, value: Tagged_Smi) {
        Self::set_Tagged_8d14(this, index, Tagged_8d14::internal_new_Tagged_Smi_674_269b3(value), SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn internal_AllocatedSize_const_32e7c(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_122a6(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_31a48(this, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfFirstElement_const_f115d(this: *const Self) -> CompressedMaybeObjectSlot {
        Self::internal_RawFieldOfElementAt_u32_const_d7a63(this, 0)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfElementAt_u32_const_d7a63(
        this: *const Self,
        index: u32,
    ) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ProtectedWeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_0f9b)
                .offset(index as isize) as *const TaggedImpl<0, u32>,
        )
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_43188(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<ProtectedWeakFixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ProtectedWeakFixedArray>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_122a6(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(ProtectedWeakFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_5af6e(xs.op_arrow() as *mut Self, capacity);
        internal_handle_T_Isolate_ptr_72_3c72b::<ProtectedWeakFixedArray>(xs, isolate)
    }

    pub unsafe fn internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_aa103(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<ProtectedWeakFixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ProtectedWeakFixedArray>(FactoryBase::<LocalFactory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_5e139(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, Self::internal_SizeFor_i32_122a6(capacity as i32), allocation, hint, kTaggedAligned));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(ProtectedWeakFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_5af6e(xs.op_arrow() as *mut Self, capacity);
        handle_T_LocalIsolate_ptr_77::<ProtectedWeakFixedArray>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_df599(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_1d11f(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_31a48(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_1d11f(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_5af6e(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_df599(this) = value;
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_122a6(capacity: i32) -> i32 {
        ProtectedWeakFixedArray::OffsetOfDataStart_ProtectedWeakFixedArray()
            .wrapping_add(capacity.wrapping_mul(kElementSize))
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn internal_get_u32_const_cf41a(this: *const Self, index: u32) -> Tagged_Smi {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Smi::internal_Relaxed_Load_const_d857f(
            (RegExpMatchInfo::objects_const(Self::derived_const(this)) as *const TaggedMember_Smi)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: Tagged_Smi, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Smi::Relaxed_Store_Tagged_Smi(
            (RegExpMatchInfo::objects(Self::derived(this)) as *mut TaggedMember_Smi).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn CopyElements_Tagged_RegExpMatchInfo(
        isolate: *mut Isolate,
        dst: internal_Tagged_c3d49<RegExpMatchInfo, Tagged_HeapObject>,
        dst_index: u32,
        src: internal_Tagged_c3d49<RegExpMatchInfo, Tagged_HeapObject>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (RegExpMatchInfo::objects(dst.op_arrow()) as *mut TaggedMember_Smi).offset(dst_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        let src_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (RegExpMatchInfo::objects(src.op_arrow()) as *mut TaggedMember_Smi).offset(src_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        Heap::CopyRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn internal_AllocatedSize_const_da738(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_1cede(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_5a7fd(this, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfFirstElement_const_24353(this: *const Self) -> CompressedObjectSlot {
        Self::internal_RawFieldOfElementAt_u32_const_3bfbf(this, 0)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfElementAt_u32_const_3bfbf(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (RegExpMatchInfo::objects_const(Self::derived_const(this)) as *const TaggedMember_Smi)
                .offset(index as isize) as *const TaggedImpl<0, u32>,
        )
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_15a24(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<RegExpMatchInfo> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<RegExpMatchInfo>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_1cede(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(RegExpMatchInfo::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_330bf(xs.op_arrow() as *mut Self, capacity);
        internal_handle_T_Isolate_ptr_72_3c72b::<RegExpMatchInfo>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_2af80(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_fcc3f(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }

    pub const kDefaultMode: WriteBarrierMode = SKIP_WRITE_BARRIER;

    #[inline]
    pub unsafe fn internal_capacity_const_1ff3a(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_feac3(*Self::internal_capacity_field_const_fcc3f(this))
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_5a7fd(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_fcc3f(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_330bf(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_2af80(this) = value;
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_1cede(capacity: i32) -> i32 {
        RegExpMatchInfo::OffsetOfDataStart_RegExpMatchInfo().wrapping_add(capacity.wrapping_mul(kElementSize))
    }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn internal_get_u32_const_6bb79(
        this: *const Self,
        index: u32,
    ) -> internal_Tagged_c3d49<Context, Tagged_HeapObject> {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Context::internal_Relaxed_Load_const_4fbeb(
            (ScriptContextTable::objects_const(Self::derived_const(this)) as *const TaggedMember_Context)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn internal_get_u32_AcquireLoadTag_const_7cef6(
        this: *const Self,
        index: u32,
        p2: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Context, Tagged_HeapObject> {
        TaggedMember_Context::internal_Acquire_Load_const_00ee9(
            (ScriptContextTable::objects_const(Self::derived_const(this)) as *const TaggedMember_Context)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_Tagged_Context(
        this: *mut Self,
        index: u32,
        value: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Context::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_5500f(
            (ScriptContextTable::objects(Self::derived(this)) as *mut TaggedMember_Context).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn CopyElements_Tagged_ScriptContextTable(
        isolate: *mut Isolate,
        dst: internal_Tagged_c3d49<ScriptContextTable, Tagged_HeapObject>,
        dst_index: u32,
        src: internal_Tagged_c3d49<ScriptContextTable, Tagged_HeapObject>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ScriptContextTable::objects(dst.op_arrow()) as *mut TaggedMember_Context).offset(dst_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        let src_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ScriptContextTable::objects(src.op_arrow()) as *mut TaggedMember_Context).offset(src_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        Heap::CopyRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn internal_AllocatedSize_const_dbc96(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_7dc9b(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_a7e22(this, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfFirstElement_const_138f1(this: *const Self) -> CompressedObjectSlot {
        Self::internal_RawFieldOfElementAt_u32_const_7e5ac(this, 0)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfElementAt_u32_const_7e5ac(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ScriptContextTable::objects_const(Self::derived_const(this)) as *const TaggedMember_Context)
                .offset(index as isize) as *const TaggedImpl<0, u32>,
        )
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_8c855(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<ScriptContextTable> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ScriptContextTable>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_7dc9b(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(ScriptContextTable::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_2d9c3(xs.op_arrow() as *mut Self, capacity);
        internal_handle_T_Isolate_ptr_72_3c72b::<ScriptContextTable>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_a323a(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).capacity_
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_a6d98(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).capacity_
    }

    #[inline]
    pub unsafe fn internal_capacity_const_4ef1a(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_feac3(*Self::internal_capacity_field_const_a6d98(this))
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_a7e22(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_a6d98(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_2d9c3(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_a323a(this) = value;
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_7dc9b(capacity: i32) -> i32 {
        ScriptContextTable::OffsetOfDataStart_ScriptContextTable().wrapping_add(capacity.wrapping_mul(kElementSize))
    }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn internal_get_u32_const_83419(this: *const Self, index: u32) -> Tagged_Object {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::internal_Relaxed_Load_const_40312(
            (TrustedFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_Object)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn internal_set_u32_Tagged_Object_WriteBarrierMode_c304f(
        this: *mut Self,
        index: u32,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::Relaxed_Store_Tagged_Object(
            (TrustedFixedArray::objects(Self::derived(this)) as *mut TaggedMember_Object).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_set_Object_enable_if_0_u32_Tagged_Smi_81_3384f(
        this: *mut Self,
        index: u32,
        value: Tagged_Smi,
    ) {
        Self::internal_set_u32_Tagged_Object_WriteBarrierMode_c304f(
            this,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn CopyElements_Tagged_TrustedFixedArray(
        isolate: *mut Isolate,
        dst: internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject>,
        dst_index: u32,
        src: internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (TrustedFixedArray::objects(dst.op_arrow()) as *mut TaggedMember_Object).offset(dst_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        let src_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (TrustedFixedArray::objects(src.op_arrow()) as *mut TaggedMember_Object).offset(src_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        Heap::CopyRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn internal_AllocatedSize_const_f31d0(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_0bd53(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_6a47c(this, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfFirstElement_const_2a123(this: *const Self) -> CompressedObjectSlot {
        Self::internal_RawFieldOfElementAt_u32_const_29b33(this, 0)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfElementAt_u32_const_29b33(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (TrustedFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_Object)
                .offset(index as isize) as *const TaggedImpl<0, u32>,
        )
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_f0305(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<TrustedFixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedFixedArray>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_0bd53(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(TrustedFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_605ca(xs.op_arrow() as *mut Self, capacity);
        internal_handle_T_Isolate_ptr_72_3c72b::<TrustedFixedArray>(xs, isolate)
    }

    pub unsafe fn internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_06eaf(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<TrustedFixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedFixedArray>(FactoryBase::<LocalFactory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_5e139(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, Self::internal_SizeFor_i32_0bd53(capacity as i32), allocation, hint, kTaggedAligned));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(TrustedFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_605ca(xs.op_arrow() as *mut Self, capacity);
        handle_T_LocalIsolate_ptr_77::<TrustedFixedArray>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_0821e(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_a8692(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_6a47c(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_a8692(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_605ca(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_0821e(this) = value;
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_0bd53(capacity: i32) -> i32 {
        TrustedFixedArray::OffsetOfDataStart_TrustedFixedArray().wrapping_add(capacity.wrapping_mul(kElementSize))
    }

    #[inline]
    pub unsafe fn internal_OffsetOfElementAt_i32_086c1(index: i32) -> i32 { Self::internal_SizeFor_i32_0bd53(index) }
}

impl TaggedArrayBase_6b0d {
    #[inline]
    pub unsafe fn internal_get_u32_const_9e362(this: *const Self, index: u32) -> Tagged_MaybeObject {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_MaybeObject::internal_Relaxed_Load_const_40835(
            (TrustedWeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_1a5fa(
        this: *mut Self,
        index: u32,
        value: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_MaybeObject::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_8192b(
            (TrustedWeakFixedArray::objects(Self::derived(this)) as *mut TaggedMember_MaybeObject)
                .offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_AllocatedSize_const_08741(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_43d4c(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_df470(this, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfFirstElement_const_2d603(this: *const Self) -> CompressedMaybeObjectSlot {
        Self::internal_RawFieldOfElementAt_u32_const_bc7ef(this, 0)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfElementAt_u32_const_bc7ef(
        this: *const Self,
        index: u32,
    ) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (TrustedWeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize) as *const TaggedImpl<0, u32>,
        )
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_9a582(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<TrustedWeakFixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedWeakFixedArray>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_43d4c(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(TrustedWeakFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_fe956(xs.op_arrow() as *mut Self, capacity);
        internal_handle_T_Isolate_ptr_72_3c72b::<TrustedWeakFixedArray>(xs, isolate)
    }

    pub unsafe fn internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_1fd5d(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<TrustedWeakFixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedWeakFixedArray>(FactoryBase::<LocalFactory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_5e139(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, Self::internal_SizeFor_i32_43d4c(capacity as i32), allocation, hint, kTaggedAligned));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(TrustedWeakFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_fe956(xs.op_arrow() as *mut Self, capacity);
        handle_T_LocalIsolate_ptr_77::<TrustedWeakFixedArray>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_152a5(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_50479(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_df470(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_50479(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_fe956(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_152a5(this) = value;
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_43d4c(capacity: i32) -> i32 {
        TrustedWeakFixedArray::OffsetOfDataStart_TrustedWeakFixedArray()
            .wrapping_add(capacity.wrapping_mul(kElementSize))
    }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline]
    pub unsafe fn internal_get_u32_const_a8eb7(this: *const Self, index: u32) -> Tagged_MaybeObject {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_MaybeObject::internal_Relaxed_Load_const_40835(
            (WeakArrayList::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn internal_get_u32_AcquireLoadTag_const_aef16(
        this: *const Self,
        index: u32,
        p2: AcquireLoadTag,
    ) -> Tagged_MaybeObject {
        TaggedMember_MaybeObject::internal_Acquire_Load_const_fb74b(
            (WeakArrayList::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_u32_Tagged_MaybeObject_RelaxedStoreTag_WriteBar(
        this: *mut Self,
        index: u32,
        value: Tagged_MaybeObject,
        tag: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_MaybeObject::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_8192b(
            (WeakArrayList::objects(Self::derived(this)) as *mut TaggedMember_MaybeObject).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_set_u32_Tagged_MaybeObject_ReleaseStoreTag_WriteBar_2cc52(
        this: *mut Self,
        index: u32,
        value: Tagged_MaybeObject,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_MaybeObject::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_1167b(
            (WeakArrayList::objects(Self::derived(this)) as *mut TaggedMember_MaybeObject).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn CopyElements_Tagged_WeakArrayList(
        isolate: *mut Isolate,
        dst: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>,
        dst_index: u32,
        src: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakArrayList::objects(dst.op_arrow()) as *mut TaggedMember_MaybeObject).offset(dst_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        let src_slot = CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakArrayList::objects(src.op_arrow()) as *mut TaggedMember_MaybeObject).offset(src_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        Heap::CopyRange_CompressedMaybeObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfFirstElement_const_97ae5(this: *const Self) -> CompressedMaybeObjectSlot {
        Self::internal_RawFieldOfElementAt_u32_const_4093d(this, 0)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfElementAt_u32_const_4093d(
        this: *const Self,
        index: u32,
    ) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakArrayList::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize) as *const TaggedImpl<0, u32>,
        )
    }

    #[inline]
    pub unsafe fn internal_capacity_field_b53f2(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).capacity_
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_21b2b(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_b53f2(this) = value;
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_d5725(capacity: i32) -> i32 {
        WeakArrayList::OffsetOfDataStart_WeakArrayList().wrapping_add(capacity.wrapping_mul(kElementSize))
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn internal_get_u32_const_15473(this: *const Self, index: u32) -> Tagged_MaybeObject {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_MaybeObject::internal_Relaxed_Load_const_40835(
            (WeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn internal_get_u32_AcquireLoadTag_const_546b8(
        this: *const Self,
        index: u32,
        p2: AcquireLoadTag,
    ) -> Tagged_MaybeObject {
        TaggedMember_MaybeObject::internal_Acquire_Load_const_fb74b(
            (WeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
        this: *mut Self,
        index: u32,
        value: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_MaybeObject::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_8192b(
            (WeakFixedArray::objects(Self::derived(this)) as *mut TaggedMember_MaybeObject).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_MaybeObject_enable_if_0(this: *mut Self, index: u32, value: Tagged_Smi) {
        Self::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            this,
            index,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(value),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn internal_set_u32_Tagged_MaybeObject_ReleaseStoreTag_WriteBar_6ede2(
        this: *mut Self,
        index: u32,
        value: Tagged_MaybeObject,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_MaybeObject::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_1167b(
            (WeakFixedArray::objects(Self::derived(this)) as *mut TaggedMember_MaybeObject).offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn CopyElements_Tagged_WeakFixedArray(
        isolate: *mut Isolate,
        dst: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
        dst_index: u32,
        src: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakFixedArray::objects(dst.op_arrow()) as *mut TaggedMember_MaybeObject).offset(dst_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        let src_slot = CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakFixedArray::objects(src.op_arrow()) as *mut TaggedMember_MaybeObject).offset(src_index as isize)
                as *const TaggedImpl<0, u32>,
        );
        Heap::CopyRange_CompressedMaybeObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }

    #[inline]
    pub unsafe fn internal_AllocatedSize_const_3bc53(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_c74b6(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_c53c8(this, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfFirstElement_const_b54b9(this: *const Self) -> CompressedMaybeObjectSlot {
        Self::internal_RawFieldOfElementAt_u32_const_8fc37(this, 0)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfElementAt_u32_const_8fc37(
        this: *const Self,
        index: u32,
    ) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize) as *const TaggedImpl<0, u32>,
        )
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_368c3(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<WeakFixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WeakFixedArray>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_c74b6(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(WeakFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_48ebf(xs.op_arrow() as *mut Self, capacity);
        internal_handle_T_Isolate_ptr_72_3c72b::<WeakFixedArray>(xs, isolate)
    }

    pub unsafe fn internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_7342b(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<WeakFixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WeakFixedArray>(FactoryBase::<LocalFactory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_5e139(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, Self::internal_SizeFor_i32_c74b6(capacity as i32), allocation, hint, kTaggedAligned));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(WeakFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_48ebf(xs.op_arrow() as *mut Self, capacity);
        handle_T_LocalIsolate_ptr_77::<WeakFixedArray>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_02812(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_18839(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_c53c8(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_18839(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_48ebf(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_02812(this) = value;
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_ReleaseStoreTag_b9704(this: *mut Self, value: u32, p2: ReleaseStoreTag) {
        AsAtomicImpl::<i32>::Release_Store_u32(Self::internal_capacity_field_02812(this), value);
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_c74b6(capacity: i32) -> i32 {
        WeakFixedArray::OffsetOfDataStart_WeakFixedArray().wrapping_add(capacity.wrapping_mul(kElementSize))
    }

    #[inline]
    pub unsafe fn internal_OffsetOfElementAt_i32_91caf(index: i32) -> i32 { Self::internal_SizeFor_i32_c74b6(index) }
}

impl TaggedArrayBase_56cf {
    #[inline]
    pub unsafe fn internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_d53ee(
        this: *mut Self,
        index: u32,
        value: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_MaybeObject::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_8192b(
            (WeakHomomorphicFixedArray::objects(Self::derived(this)) as *mut TaggedMember_MaybeObject)
                .offset(index as isize),
            Self::derived(this) as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_AllocatedSize_const_f7fc1(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_1e131(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_24bd4(this, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfFirstElement_const_16ab6(this: *const Self) -> CompressedMaybeObjectSlot {
        Self::internal_RawFieldOfElementAt_u32_const_7bc49(this, 0)
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfElementAt_u32_const_7bc49(
        this: *const Self,
        index: u32,
    ) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakHomomorphicFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize) as *const TaggedImpl<0, u32>,
        )
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_98c1d(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<WeakHomomorphicFixedArray> {
        // Note 0-capacity is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-capacity instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WeakHomomorphicFixedArray>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_1e131(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(WeakHomomorphicFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::internal_set_capacity_u32_6b8c4(xs.op_arrow() as *mut Self, capacity);
        internal_handle_T_Isolate_ptr_72_3c72b::<WeakHomomorphicFixedArray>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_c0428(this: *mut Self) -> *mut u32 {
        &raw mut (*Self::derived(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_1ce79(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_24bd4(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_1ce79(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_set_capacity_u32_6b8c4(this: *mut Self, value: u32) {
        *Self::internal_capacity_field_c0428(this) = value;
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_1e131(capacity: i32) -> i32 {
        WeakHomomorphicFixedArray::OffsetOfDataStart_WeakHomomorphicFixedArray()
            .wrapping_add(capacity.wrapping_mul(kElementSize))
    }
}

impl TaggedArrayBase_bd90 {
    #[inline]
    pub unsafe fn internal_AllocatedSize_const_40055(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_e668d(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut Self::internal_capacity_AcquireLoadTag_const_d15d9(this, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_capacity_field_const_b0260(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }

    #[inline]
    pub unsafe fn internal_capacity_AcquireLoadTag_const_d15d9(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            Self::internal_capacity_field_const_b0260(this),
        ))
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_e668d(capacity: i32) -> i32 {
        SloppyArgumentsElements::OffsetOfDataStart_SloppyArgumentsElements()
            .wrapping_add(capacity.wrapping_mul(kElementSize))
    }

    #[inline]
    pub unsafe fn internal_OffsetOfElementAt_i32_5bfb6(index: i32) -> i32 { Self::internal_SizeFor_i32_e668d(index) }
}

impl FixedArray {
    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<Self> {
        if length > FixedArrayBase::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle::<Self>::new_T_172::<ReadOnly<Self>>(RootsTable::empty_fixed_array(Isolate::roots_table(
                isolate,
            )));
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(TaggedArrayBase_FixedArray_Object::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_62a80(isolate, length, &raw mut no_gc, allocation, hint), SourceLocation::CurrentIfDebug());
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_FixedArray_Object::internal_RawFieldOfFirstElement_const_04709(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(roots.undefined_value()),
            length as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<Self> {
        if length > FixedArrayBase::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle::<Self>::new_T_172::<ReadOnly<Self>>(RootsTable::empty_fixed_array(
                LocalIsolate::roots_table(isolate),
            ));
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(TaggedArrayBase_FixedArray_Object::internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_16159(isolate, length, &raw mut no_gc, allocation, hint), SourceLocation::CurrentIfDebug());
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_FixedArray_Object::internal_RawFieldOfFirstElement_const_04709(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(roots.undefined_value()),
            length as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New<T: Copy>(
        isolate: *mut Isolate,
        length: u32,
        elements_callback: JsonParser_BuildJsonArray_Lambda_1043<T>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<Self> {
        if length > FixedArrayBase::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle::<Self>::new_T_172::<ReadOnly<Self>>(RootsTable::empty_fixed_array(Isolate::roots_table(
                isolate,
            )));
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(TaggedArrayBase_FixedArray_Object::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_62a80(isolate, length, &raw mut no_gc, allocation, hint), SourceLocation::CurrentIfDebug());
        let write_barrier: WriteBarrierMode =
            if allocation == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        for i in 0..length {
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                result.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                JsonParser_BuildJsonArray_Lambda_1043::<T>::call(&raw const elements_callback, i),
                write_barrier,
            );
        }
        result
    }
}

impl TrustedFixedArray {
    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, capacity: u32, allocation: AllocationType) -> Handle<Self> {
        if capacity > Self::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        // TODO(saelo): once we have trusted read-only roots, we can return the
        // empty_trusted_fixed_array here. Currently this isn't possible because the
        // (mutable) empty_trusted_fixed_array will be created via this function.
        // The same is true for the other trusted-space arrays below.

        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_TrustedCast_T_SourceLocation_390_77a4d::<Self, Self>(
            TaggedArrayBase_bb52::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_f0305(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_bb52::internal_RawFieldOfFirstElement_const_2a123(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_bb52,
            )
            .base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle<Self> {
        if capacity > Self::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        // TODO(saelo): once we have trusted read-only roots, we can return the
        // empty_trusted_fixed_array here. Currently this isn't possible because the
        // (mutable) empty_trusted_fixed_array will be created via this function.
        // The same is true for the other trusted-space arrays below.

        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_TrustedCast_T_SourceLocation_390_77a4d::<Self, Self>(
            TaggedArrayBase_bb52::internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_06eaf(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_bb52::internal_RawFieldOfFirstElement_const_2a123(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_bb52,
            )
            .base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl ProtectedFixedArray {
    /// Allocate a new ProtectedFixedArray of the given capacity, initialized with
    /// Smi::zero().
    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, capacity: u32) -> Handle<Self> {
        if capacity > Self::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_TrustedCast_T_SourceLocation_390_77a4d::<Self, Self>(
            TaggedArrayBase_a8fc::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_ffc90(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation_type::kTrusted,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_a8fc::internal_RawFieldOfFirstElement_const_2ec4d(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_a8fc,
            )
            .base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(isolate: *mut LocalIsolate, capacity: u32) -> Handle<Self> {
        if capacity > Self::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_TrustedCast_T_SourceLocation_390_77a4d::<Self, Self>(
            TaggedArrayBase_a8fc::internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_0c868(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation_type::kTrusted,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_a8fc::internal_RawFieldOfFirstElement_const_2ec4d(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_a8fc,
            )
            .base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl<Derived: Copy, ElementT_: Copy, Super: Copy> TaggedArrayBase<Derived, ElementT_, Super> {
    #[inline]
    pub unsafe fn NewCapacityForIndex(index: u32, old_capacity: u32) -> u32 {
        // Note this is currently based on JSObject::NewElementsCapacity.
        let mut capacity = old_capacity;
        loop {
            capacity = capacity.wrapping_add(capacity >> 1).wrapping_add(16);
            if capacity > index {
                break;
            }
        }
        capacity
    }

    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut Derived { this as *mut Derived }

    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const Derived { this as *const Derived }
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_feac3((*this).capacity_)
    }

    #[inline]
    pub unsafe fn capacity_RelaxedLoadTag(
        this: *const Self,
        p1: RelaxedLoadTag,
    ) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Relaxed_Load_const_u32(
            &raw const (*this).capacity_,
        ))
    }

    /// The function returns an alias instead of uint32_t to incrementally convert
    /// callsites without missing any implicit casts.
    #[inline]
    pub unsafe fn length(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_feac3((*this).length_)
    }

    #[inline]
    pub unsafe fn ulength(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> { Self::length(this) }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length_ = value; }
}

impl FixedArray {
    /// For compatibility with FixedDoubleArray:
    /// TODO(jgruber): Only needed for FixedArrays used as JSObject elements.
    #[inline]
    pub unsafe fn is_the_hole(this: *mut Self, isolate: *mut Isolate, index: u32) -> bool {
        IsTheHole(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            this as *const TaggedArrayBase_FixedArray_Object,
            index,
        ))
    }

    #[inline]
    pub unsafe fn set_the_hole(this: *mut Self, isolate: *mut Isolate, index: u32) {
        Self::set_the_hole_ReadOnlyRoots(this, ReadOnlyRoots::new_Isolate_ptr(isolate), index);
    }

    #[inline]
    pub unsafe fn set_the_hole_ReadOnlyRoots(this: *mut Self, ro_roots: ReadOnlyRoots, index: u32) {
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            this as *mut TaggedArrayBase_FixedArray_Object,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(ro_roots.the_hole_value().base.base.base),
            SKIP_WRITE_BARRIER,
        );
    }

    /// TODO(jgruber): Only needed for FixedArrays used as JSObject elements.
    #[inline]
    pub unsafe fn FillWithHoles(this: *mut Self, from: u32, to: u32) {
        let roots = GetReadOnlyRoots();
        for i in from..to {
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                this as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                SKIP_WRITE_BARRIER,
            );
        }
    }

    /// TODO(jgruber): Only needed for FixedArrays used as JSObject elements.
    #[inline]
    pub unsafe fn MoveElements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: u32,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_FixedArray_Object::MoveElements(
            isolate,
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dst_index,
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            src_index,
            len,
            mode,
        );
    }

    #[inline]
    pub unsafe fn CopyElements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: u32,
        src: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_FixedArray_Object::CopyElements_Tagged_FixedArray(
            isolate,
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dst_index,
            src,
            src_index,
            len,
            mode,
        );
    }

    #[inline]
    pub unsafe fn Resize(
        isolate: *mut Isolate,
        xs: DirectHandle<Self>,
        new_capacity: u32,
        allocation: AllocationType,
        mode: WriteBarrierMode,
    ) -> Handle<Self> {
        let ys = Self::New_Isolate(isolate, new_capacity, allocation, AllocationHint::new());
        let elements_to_copy = new_capacity.min(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut TaggedArrayBase_FixedArray_Object::internal_capacity_const_21945(
                xs.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            ),
        ));
        TaggedArrayBase_FixedArray_Object::CopyElements_Tagged_FixedArray(
            isolate,
            ys.internal_op_deref_const_a21ff(),
            0,
            xs.internal_op_deref_const_6bcd5(),
            0,
            elements_to_copy,
            mode,
        );
        ys
    }
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        // TODO(375937549): Convert to uint32_t.
        TaggedArrayBase_WeakArrayList_c721::internal_SizeFor_i32_d5725(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::capacity_RelaxedLoadTag(
                this,
                kRelaxedLoad,
            )) as i32,
        )
    }
}

impl WeakFixedArray {
    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        allocation: AllocationType,
        initial_value: MaybeDirectHandle<Object>,
    ) -> Handle<Self> {
        let _cmp = CmpLEImpl_u32_u32(capacity, kMaxCapacity);
        rt::check!(_cmp, V8_Fatal, c"capacity <= kMaxCapacity");
        if capacity == 0 {
            return Handle::<Self>::new_T_172::<ReadOnly<Self>>(RootsTable::empty_weak_fixed_array(
                Isolate::roots_table(isolate),
            ));
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(TaggedArrayBase_WeakFixedArray_MaybeObject::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_368c3(isolate, capacity, &raw mut no_gc, allocation, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        MemsetTagged_T::<CompressedMaybeObjectSlot>(
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_RawFieldOfFirstElement_const_b54b9(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            )
            .base,
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(if initial_value.is_null() {
                Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base)
            } else {
                initial_value.ToHandleChecked().internal_op_deref_const_1a7e3()
            }),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        allocation: AllocationType,
        initial_value: MaybeDirectHandle<Object>,
    ) -> Handle<Self> {
        let _cmp = CmpLEImpl_u32_u32(capacity, kMaxCapacity);
        rt::check!(_cmp, V8_Fatal, c"capacity <= kMaxCapacity");
        if capacity == 0 {
            return Handle::<Self>::new_T_172::<ReadOnly<Self>>(RootsTable::empty_weak_fixed_array(
                LocalIsolate::roots_table(isolate),
            ));
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(TaggedArrayBase_WeakFixedArray_MaybeObject::internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_7342b(isolate, capacity, &raw mut no_gc, allocation, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        MemsetTagged_T::<CompressedMaybeObjectSlot>(
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_RawFieldOfFirstElement_const_b54b9(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            )
            .base,
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(if initial_value.is_null() {
                Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base)
            } else {
                initial_value.ToHandleChecked().internal_op_deref_const_1a7e3()
            }),
            capacity as usize,
        );
        result
    }
}

impl WeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        allocation: AllocationType,
        initial_value: MaybeDirectHandle<Object>,
    ) -> Handle<Self> {
        let _cmp = CmpLEImpl_u32_u32(capacity, kMaxCapacity);
        rt::check!(_cmp, V8_Fatal, c"capacity <= kMaxCapacity");
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(
            TaggedArrayBase_56cf::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_98c1d(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        MemsetTagged_T::<CompressedMaybeObjectSlot>(
            TaggedArrayBase_56cf::internal_RawFieldOfFirstElement_const_16ab6(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_56cf,
            )
            .base,
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(if initial_value.is_null() {
                Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base)
            } else {
                initial_value.ToHandleChecked().internal_op_deref_const_1a7e3()
            }),
            capacity as usize,
        );
        result
    }
}

impl TrustedWeakFixedArray {
    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, capacity: u32) -> Handle<Self> {
        if capacity > TrustedFixedArray::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_TrustedCast_T_SourceLocation_390_77a4d::<Self, Self>(
            TaggedArrayBase_6b0d::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_9a582(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation_type::kTrusted,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_T::<CompressedMaybeObjectSlot>(
            TaggedArrayBase_6b0d::internal_RawFieldOfFirstElement_const_2d603(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_6b0d,
            )
            .base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(isolate: *mut LocalIsolate, capacity: u32) -> Handle<Self> {
        if capacity > TrustedFixedArray::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_TrustedCast_T_SourceLocation_390_77a4d::<Self, Self>(
            TaggedArrayBase_6b0d::internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_1fd5d(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation_type::kTrusted,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_T::<CompressedMaybeObjectSlot>(
            TaggedArrayBase_6b0d::internal_RawFieldOfFirstElement_const_2d603(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_6b0d,
            )
            .base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl ProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, capacity: u32) -> Handle<Self> {
        if capacity > TrustedFixedArray::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_TrustedCast_T_SourceLocation_390_77a4d::<Self, Self>(
            TaggedArrayBase_0a70::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_43188(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation_type::kTrusted,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_T::<CompressedMaybeObjectSlot>(
            TaggedArrayBase_0a70::internal_RawFieldOfFirstElement_const_f115d(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_0a70,
            )
            .base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(isolate: *mut LocalIsolate, capacity: u32) -> Handle<Self> {
        if capacity > TrustedFixedArray::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_TrustedCast_T_SourceLocation_390_77a4d::<Self, Self>(
            TaggedArrayBase_0a70::internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_aa103(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation_type::kTrusted,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_T::<CompressedMaybeObjectSlot>(
            TaggedArrayBase_0a70::internal_RawFieldOfFirstElement_const_f115d(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_0a70,
            )
            .base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn Get(this: *const Self, index: u32) -> Tagged_MaybeObject {
        TaggedArrayBase_WeakArrayList_c721::internal_get_u32_const_a8eb7(
            this as *const TaggedArrayBase_WeakArrayList_c721,
            index,
        )
    }

    /// Set the element at index to obj. The underlying array must be large enough.
    /// If you need to grow the WeakArrayList, use the static AddToEnd() method
    /// instead.
    #[inline]
    pub unsafe fn Set_Tagged_MaybeObject(
        this: *mut Self,
        index: u32,
        value: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_WeakArrayList_c721::set_u32_Tagged_MaybeObject_RelaxedStoreTag_WriteBar(
            this as *mut TaggedArrayBase_WeakArrayList_c721,
            index,
            value,
            kRelaxedStore,
            mode,
        );
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, index: u32, value: Tagged_Smi) {
        Self::Set_Tagged_MaybeObject(
            this,
            index,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(value),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn CopyElements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: u32,
        src: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_WeakArrayList_c721::CopyElements_Tagged_WeakArrayList(
            isolate,
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dst_index,
            src,
            src_index,
            len,
            mode,
        );
    }
}

impl WeakArrayList_Iterator_ {
    #[inline]
    pub unsafe fn Next(this: *mut Self) -> Tagged_HeapObject {
        if !(*this).array_.base.is_null() {
            let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
                (*this).array_.op_arrow(),
            ));
            while (*this).index_ < array_len {
                let item = WeakArrayList::Get((*this).array_.op_arrow(), {
                    let v_1 = (*this).index_;
                    (*this).index_ = v_1.wrapping_add(1);
                    v_1
                });
                if !item.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                    return item
                        .base
                        .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>();
                }
            }
            (*this).array_ = internal_Tagged_c3d49::<WeakArrayList, Tagged_HeapObject>::new();
        }
        Tagged_HeapObject::new()
    }
}

impl ArrayList {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ as i32 }

    /// The function returns an alias instead of uint32_t to force conversion at
    /// the callsites without missing any implicit casts.
    #[inline]
    pub unsafe fn ulength(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(Self::length(this) as u32)
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length_ = value; }

    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, capacity: u32, allocation: AllocationType) -> DirectHandle<Self> {
        if capacity == 0 {
            return DirectHandle::<Self>::internal_new_T_674_84c5b::<ReadOnly<Self>>(RootsTable::empty_array_list(
                Isolate::roots_table(isolate),
            ));
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(TaggedArrayBase_ArrayList_Object_HeapObject::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_f3970(isolate, capacity, &raw mut no_gc, allocation, AllocationHint::new()), SourceLocation::CurrentIfDebug()));
        Self::set_length(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_ArrayList_Object_HeapObject::internal_RawFieldOfFirstElement_const_4d484(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(roots.undefined_value()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        if capacity == 0 {
            return DirectHandle::<Self>::internal_new_T_674_84c5b::<ReadOnly<Self>>(RootsTable::empty_array_list(
                LocalIsolate::roots_table(isolate),
            ));
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(TaggedArrayBase_ArrayList_Object_HeapObject::internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_37a80(isolate, capacity, &raw mut no_gc, allocation, AllocationHint::new()), SourceLocation::CurrentIfDebug()));
        Self::set_length(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_ArrayList_Object_HeapObject::internal_RawFieldOfFirstElement_const_4d484(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(roots.undefined_value()),
            capacity as usize,
        );
        result
    }
}

impl FixedArray {
    pub unsafe fn Grow_DirectHandle(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        index: u32,
    ) -> DirectHandle<Self> {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        if index >= len {
            let new_capacity = TaggedArrayBase_FixedArray_Object::NewCapacityForIndex(index, len);
            array =
                DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(
                    Self::Resize(isolate, array, new_capacity, allocation_type::kYoung, UPDATE_WRITE_BARRIER),
                    SourceLocation::CurrentIfDebug(),
                ));
            // TODO(jgruber): This is somewhat subtle - other FixedArray methods
            // use `undefined` as a filler. Make this more explicit.
            Self::FillWithHoles(array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), len, new_capacity);
        }
        array
    }

    pub unsafe fn Grow_Handle(isolate: *mut Isolate, mut array: Handle<Self>, index: u32) -> Handle<Self> {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            array.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        if index >= len {
            let new_capacity = TaggedArrayBase_FixedArray_Object::NewCapacityForIndex(index, len);
            array = internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(
                Self::Resize(
                    isolate,
                    DirectHandle::<Self>::internal_new_T_674_f08ef(array),
                    new_capacity,
                    allocation_type::kYoung,
                    UPDATE_WRITE_BARRIER,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            // TODO(jgruber): This is somewhat subtle - other FixedArray methods
            // use `undefined` as a filler. Make this more explicit.
            Self::FillWithHoles(array.internal_op_arrow_const_e867b().op_arrow(), len, new_capacity);
        }
        array
    }

    /// Return a grown copy if the index is bigger than the array's length.
    pub unsafe fn SetAndGrow_DirectHandle_DirectHandle_Object(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        index: u32,
        value: DirectHandle<Object>,
    ) -> DirectHandle<Self> {
        array = Self::Grow_DirectHandle(isolate, array, index);
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            index,
            value.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
        array
    }

    pub unsafe fn SetAndGrow_Handle_DirectHandle_Object(
        isolate: *mut Isolate,
        mut array: Handle<Self>,
        index: u32,
        value: DirectHandle<Object>,
    ) -> Handle<Self> {
        array = Self::Grow_Handle(isolate, array, index);
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            array.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            index,
            value.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
        array
    }

    pub unsafe fn SetAndGrow_DirectHandle(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        index: u32,
        value: Tagged_Smi,
    ) -> DirectHandle<Self> {
        array = Self::Grow_DirectHandle(isolate, array, index);
        TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            index,
            value,
        );
        array
    }

    pub unsafe fn SetAndGrow_Handle(
        isolate: *mut Isolate,
        mut array: Handle<Self>,
        index: u32,
        value: Tagged_Smi,
    ) -> Handle<Self> {
        array = Self::Grow_Handle(isolate, array, index);
        TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            array.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            index,
            value,
        );
        array
    }

    pub unsafe fn RightTrim(this: *mut Self, isolate: *mut Isolate, new_capacity: u32) {
        TaggedArrayBase_FixedArray_Object::internal_RightTrim_Isolate_ptr_u32_a94f7(
            this as *mut TaggedArrayBase_FixedArray_Object,
            isolate,
            new_capacity,
        );
    }

    /// Right-trims the array, and canonicalizes length 0 to empty_fixed_array.
    pub unsafe fn RightTrimOrEmpty_DirectHandle(
        isolate: *mut Isolate,
        array: DirectHandle<Self>,
        new_length: u32,
    ) -> DirectHandle<Self> {
        if new_length == 0 {
            return DirectHandle::<Self>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        Self::RightTrim(array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, new_length);
        array
    }

    pub unsafe fn RightTrimOrEmpty_Handle(isolate: *mut Isolate, array: Handle<Self>, new_length: u32) -> Handle<Self> {
        if new_length == 0 {
            return FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            );
        }
        Self::RightTrim(array.internal_op_arrow_const_e867b().op_arrow(), isolate, new_length);
        array
    }
}

impl ArrayList {
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        obj: Tagged_Smi,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::ulength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let new_length = length.wrapping_add(1);
        array = Self::EnsureSpace(isolate, array, new_length, allocation);
        TaggedArrayBase_ArrayList_Object_HeapObject::internal_set_u32_Tagged_Object_WriteBarrierMode_3f38a(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            length,
            Tagged_Object::new_TaggedImpl_1_usize(obj.base),
            SKIP_WRITE_BARRIER,
        );
        Self::set_length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), new_length);
        array
    }

    pub unsafe fn internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        obj: DirectHandle<Object>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::ulength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let new_length = length.wrapping_add(1);
        array = Self::EnsureSpace(isolate, array, new_length, allocation);
        TaggedArrayBase_ArrayList_Object_HeapObject::internal_set_u32_Tagged_Object_WriteBarrierMode_3f38a(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            length,
            obj.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
        Self::set_length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), new_length);
        array
    }

    pub unsafe fn internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        obj0: DirectHandle<Object>,
        obj1: DirectHandle<Object>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::ulength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let new_length = length.wrapping_add(2);
        array = Self::EnsureSpace(isolate, array, new_length, allocation);
        TaggedArrayBase_ArrayList_Object_HeapObject::internal_set_u32_Tagged_Object_WriteBarrierMode_3f38a(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            length,
            obj0.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
        TaggedArrayBase_ArrayList_Object_HeapObject::internal_set_u32_Tagged_Object_WriteBarrierMode_3f38a(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            length.wrapping_add(1),
            obj1.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
        Self::set_length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), new_length);
        array
    }

    pub unsafe fn ToFixedArray(
        isolate: *mut Isolate,
        array: DirectHandle<Self>,
        allocation: AllocationType,
    ) -> DirectHandle<FixedArray> {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::ulength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        if length == 0 {
            return DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let result = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(FixedArray::New_Isolate(
            isolate,
            length,
            allocation,
            AllocationHint::new(),
        ));
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut mode,
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            no_gc,
        );
        let _mode = rt::guard(&raw mut mode);
        let dst_slot = TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            0,
        );
        let src_slot = TaggedArrayBase_ArrayList_Object_HeapObject::internal_RawFieldOfElementAt_u32_const_f4f07(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            0,
        );
        Heap::CopyRange_CompressedObjectSlot(
            Isolate::heap(isolate),
            result.internal_op_deref_const_6bcd5().base,
            dst_slot,
            src_slot,
            length,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        result
    }

    /// Right-trim the array.
    /// Invariant: 0 < new_length <= length()
    pub unsafe fn RightTrim(this: *mut Self, isolate: *mut Isolate, new_capacity: u32) {
        TaggedArrayBase_ArrayList_Object_HeapObject::internal_RightTrim_Isolate_ptr_u32_bb9c1(
            this as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            isolate,
            new_capacity,
        );
        if new_capacity < *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::ulength(this)) {
            Self::set_length(this, new_capacity);
        }
    }

    pub unsafe fn EnsureSpace(
        isolate: *mut Isolate,
        array: DirectHandle<Self>,
        length: u32,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let old_capacity = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut TaggedArrayBase_ArrayList_Object_HeapObject::internal_capacity_const_1ebd6(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            ),
        );
        if old_capacity >= length {
            return array;
        }
        let old_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::ulength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        // Ensure calculation matches CodeStubAssembler::ArrayListEnsureSpace.
        let new_capacity = length.wrapping_add((length / 2).max(2));
        let new_array = Self::New_Isolate(isolate, new_capacity, allocation);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::set_length(new_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), old_length);
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut mode,
            new_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            no_gc,
        );
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBase_ArrayList_Object_HeapObject::CopyElements(
            isolate,
            new_array.internal_op_deref_const_6bcd5(),
            0,
            array.internal_op_deref_const_6bcd5(),
            0,
            old_length,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        new_array
    }
}

impl WeakArrayList {
    pub unsafe fn AddToEnd(
        isolate: *mut Isolate,
        mut array: Handle<Self>,
        value: MaybeObjectDirectHandle,
    ) -> Handle<Self> {
        let mut length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::length(
            array.internal_op_arrow_const_e867b().op_arrow(),
        ));
        array = Self::EnsureSpace(isolate, array, length.wrapping_add(1), allocation_type::kYoung);
        let raw = array.internal_op_deref_const_a21ff();
        // Reload length; GC might have removed elements from the array.
        length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::length(raw.op_arrow()));
        Self::Set_Tagged_MaybeObject(raw.op_arrow(), length, value.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_length(raw.op_arrow(), length.wrapping_add(1));
        array
    }

    pub unsafe fn AddToEnd_Tagged_Smi(
        isolate: *mut Isolate,
        mut array: Handle<Self>,
        value1: MaybeObjectDirectHandle,
        value2: Tagged_Smi,
    ) -> Handle<Self> {
        let mut length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::length(
            array.internal_op_arrow_const_e867b().op_arrow(),
        ));
        array = Self::EnsureSpace(isolate, array, length.wrapping_add(2), allocation_type::kYoung);
        let raw = array.internal_op_deref_const_a21ff();
        // Reload length; GC might have removed elements from the array.
        length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::length(
            array.internal_op_arrow_const_e867b().op_arrow(),
        ));
        Self::Set_Tagged_MaybeObject(raw.op_arrow(), length, value1.op_deref(), UPDATE_WRITE_BARRIER);
        Self::Set(raw.op_arrow(), length.wrapping_add(1), value2);
        Self::set_length(raw.op_arrow(), length.wrapping_add(2));
        array
    }

    /// Appends an element to the array and possibly compacts and shrinks live weak
    /// references to the start of the collection. Only use this method when
    /// indices to elements can change.
    pub unsafe fn Append(
        isolate: *mut Isolate,
        mut array: DirectHandle<Self>,
        value: MaybeObjectDirectHandle,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let raw = array.internal_op_deref_const_6bcd5();
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::length(raw.op_arrow()));
        if length < *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::capacity(raw.op_arrow())) {
            Self::Set_Tagged_MaybeObject(raw.op_arrow(), length, value.op_deref(), UPDATE_WRITE_BARRIER);
            Self::set_length(raw.op_arrow(), length.wrapping_add(1));
            return array;
        }
        // Not enough space in the array left, either grow, shrink or
        // compact the array.
        let new_length = Self::CountLiveElements(raw.op_arrow()).wrapping_add(1);
        let shrink = new_length < length / 4;
        let grow = 3u32.wrapping_mul(length / 4) < new_length;
        if shrink || grow {
            // Grow or shrink array and compact out-of-place.
            let new_capacity = Self::CapacityForLength(new_length);
            array = Factory::CompactWeakArrayList(Isolate::factory(isolate), array, new_capacity, allocation);
        } else {
            // Perform compaction in the current array.
            Self::Compact(array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
        }
        // Now append value to the array, there should always be enough space now.
        let raw = array.internal_op_deref_const_6bcd5();
        // Reload length, allocation might have killed some weak refs.
        let index = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::length(raw.op_arrow()));
        Self::Set_Tagged_MaybeObject(raw.op_arrow(), index, value.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_length(raw.op_arrow(), index.wrapping_add(1));
        array
    }

    pub unsafe fn Compact(this: *mut Self, isolate: *mut Isolate) {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::length(this));
        let mut new_length: u32 = 0;
        for i in 0..length {
            let value = Self::Get(this, i);
            if !value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                if new_length != i {
                    Self::Set_Tagged_MaybeObject(this, new_length, value, UPDATE_WRITE_BARRIER);
                }
                new_length = new_length.wrapping_add(1);
            }
        }
        Self::set_length(this, new_length);
    }

    pub unsafe fn IsFull(this: *const Self) -> bool {
        base_op_eq_T_T_53011::<HeapObjectSizeTag>(Self::length(this), Self::capacity(this))
    }

    pub unsafe fn EnsureSpace(
        isolate: *mut Isolate,
        mut array: Handle<Self>,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<Self> {
        let capacity = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::capacity(
            array.internal_op_arrow_const_e867b().op_arrow(),
        ));
        if capacity < length {
            let grow_by = Self::CapacityForLength(length).wrapping_sub(capacity);
            array = Factory::CopyWeakArrayListAndGrow(
                Isolate::factory(isolate),
                DirectHandle::<Self>::internal_new_T_674_f08ef(array),
                grow_by,
                allocation,
            );
        }
        array
    }

    /// Returns the number of non-cleaned weak references in the array.
    pub unsafe fn CountLiveWeakReferences(this: *const Self) -> u32 {
        let mut live_weak_references: u32 = 0;
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::length(this));
        for i in 0..len {
            if Self::Get(this, i).base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                live_weak_references = live_weak_references.wrapping_add(1);
            }
        }
        live_weak_references
    }

    /// Returns the number of non-cleaned elements in the array.
    pub unsafe fn CountLiveElements(this: *const Self) -> u32 {
        let mut non_cleared_objects: u32 = 0;
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::length(this));
        for i in 0..len {
            if !Self::Get(this, i).base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                non_cleared_objects = non_cleared_objects.wrapping_add(1);
            }
        }
        non_cleared_objects
    }

    pub unsafe fn RemoveOne(this: *mut Self, value: MaybeObjectDirectHandle) -> bool {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::length(this));
        let last_index = (len as i32).wrapping_sub(1);
        // Optimize for the most recently added element to be removed again.
        let cleared_value = ClearedValue();
        let mut i = last_index;
        while i >= 0 {
            'next: {
                if Self::Get(this, i as u32).base.op_ne::<0>(value.op_deref().base) {
                    break 'next;
                }
                // Move the last element into this slot (or no-op, if this is the last
                // slot).
                Self::Set_Tagged_MaybeObject(this, i as u32, Self::Get(this, last_index as u32), UPDATE_WRITE_BARRIER);
                Self::Set_Tagged_MaybeObject(
                    this,
                    last_index as u32,
                    Tagged_MaybeObject::new_Tagged_ClearedWeakValue(cleared_value),
                    UPDATE_WRITE_BARRIER,
                );
                Self::set_length(this, last_index as u32);
                return true;
            }
            i = i.wrapping_sub(1);
        }
        false
    }

    pub unsafe fn Contains(this: *mut Self, value: Tagged_MaybeObject) -> bool {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::length(this));
        for i in 0..len {
            if Self::Get(this, i).base.op_eq::<0>(value.base) {
                return true;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase<Derived, ElementT_, Super> {
    pub base: Super,
    pub _of: std::marker::PhantomData<(Derived, ElementT_)>,
}

pub type TaggedArrayBase_ArrayList_Object_HeapObject = TaggedArrayBase<ArrayList, Object, HeapObject>;

pub type TaggedArrayBase_ebc1 = TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell, FixedArrayBase>;

pub type TaggedArrayBase_FixedArray_Object = TaggedArrayBase<FixedArray, Object, FixedArrayBase>;

pub type TaggedArrayBase_bc34 = TaggedArrayBase<ObjectBoilerplateDescription, Object, FixedArrayBase>;

pub type TaggedArrayBase_a8fc =
    TaggedArrayBase<ProtectedFixedArray, internal_Union_e13b5<Smi, TrustedObject>, TrustedFixedArrayBase>;

pub type TaggedArrayBase_0a70 = TaggedArrayBase<ProtectedWeakFixedArray, Union_Smi_5528, TrustedFixedArrayBase>;

pub type TaggedArrayBase_RegExpMatchInfo_Smi = TaggedArrayBase<RegExpMatchInfo, Smi, FixedArrayBase>;

pub type TaggedArrayBase_442b = TaggedArrayBase<ScriptContextTable, Context, HeapObject>;

pub type TaggedArrayBase_bd90 =
    TaggedArrayBase<SloppyArgumentsElements, internal_Union_e13b5<Smi, Hole>, FixedArrayBase>;

pub type TaggedArrayBase_bb52 = TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>;

pub type TaggedArrayBase_6b0d = TaggedArrayBase<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>;

pub type TaggedArrayBase_WeakArrayList_c721 = TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>;

pub type TaggedArrayBase_WeakFixedArray_MaybeObject = TaggedArrayBase<WeakFixedArray, MaybeObject, FixedArrayBase>;

pub type TaggedArrayBase_56cf = TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject, FixedArrayBase>;

pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;

pub const kElementSize: i32 = kTaggedSize;

/// Maximal allowed capacity, in number of elements. Chosen s.t. the byte size
/// fits into a Smi which is necessary for being able to create a free space
/// filler.
pub const kMaxCapacity: u32 = kMaxFixedArrayCapacity;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray {
    pub base: TaggedArrayBase_FixedArray_Object,
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

impl FixedArray {
    pub const kMapRootIndex: RootIndex = root_index::kFixedArrayMap;

    pub const kMaxLength: u32 = kMaxCapacity;

    pub const kMaxRegularLength: i32 = ((kMaxRegularHeapObjectSize as usize
        - (size_of::<HeapObject>() + kUInt32Size as usize))
        / kTaggedSize as usize) as i32;

    #[inline]
    pub unsafe fn OffsetOfDataStart_EphemeronHashTable() -> i32 {
        offset_of!(EphemeronHashTable, base.base.base.base.flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn OffsetOfDataStart_FixedArray() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_Object; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_Object; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedArray {
    pub base: TaggedArrayBase_bb52,
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

impl TrustedFixedArray {
    pub const kMapRootIndex: RootIndex = root_index::kTrustedFixedArrayMap;

    pub const kMaxLength: u32 = kMaxCapacity;

    #[inline]
    pub unsafe fn OffsetOfDataStart_TrustedFixedArray() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_Object; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_Object; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedFixedArray {
    pub base: TaggedArrayBase_a8fc,
    pub flexible_array_member_data_: [TaggedMember_b24f; 0],
}

impl ProtectedFixedArray {
    pub const kMapRootIndex: RootIndex = root_index::kProtectedFixedArrayMap;

    pub const kMaxLength: u32 = kMaxCapacity;

    #[inline]
    pub unsafe fn OffsetOfDataStart_ProtectedFixedArray() -> i32 {
        offset_of!(Self, flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_b24f; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_b24f; 0] {
        &raw mut (*this).flexible_array_member_data_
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
    pub base: TaggedArrayBase_WeakFixedArray_MaybeObject,
    pub flexible_array_member_data_: [TaggedMember_MaybeObject; 0],
}

impl WeakFixedArray {
    pub const kMapRootIndex: RootIndex = root_index::kWeakFixedArrayMap;

    #[inline]
    pub unsafe fn OffsetOfDataStart_WeakFixedArray() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_MaybeObject; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_MaybeObject; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakHomomorphicFixedArray {
    pub base: TaggedArrayBase_56cf,
    pub flexible_array_member_data_: [TaggedMember_MaybeObject; 0],
}

impl WeakHomomorphicFixedArray {
    pub const kMapRootIndex: RootIndex = root_index::kWeakHomomorphicFixedArrayMap;

    #[inline]
    pub unsafe fn OffsetOfDataStart_WeakHomomorphicFixedArray() -> i32 {
        offset_of!(Self, flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_MaybeObject; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_MaybeObject; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedWeakFixedArray {
    pub base: TaggedArrayBase_6b0d,
    pub flexible_array_member_data_: [TaggedMember_MaybeObject; 0],
}

impl TrustedWeakFixedArray {
    pub const kMapRootIndex: RootIndex = root_index::kTrustedWeakFixedArrayMap;

    #[inline]
    pub unsafe fn OffsetOfDataStart_TrustedWeakFixedArray() -> i32 {
        offset_of!(Self, flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_MaybeObject; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_MaybeObject; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedWeakFixedArray {
    pub base: TaggedArrayBase_0a70,
    pub flexible_array_member_data_: [TaggedMember_0f9b; 0],
}

impl ProtectedWeakFixedArray {
    pub const kMapRootIndex: RootIndex = root_index::kProtectedWeakFixedArrayMap;

    #[inline]
    pub unsafe fn OffsetOfDataStart_ProtectedWeakFixedArray() -> i32 {
        offset_of!(Self, flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_0f9b; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_0f9b; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayList {
    pub base: TaggedArrayBase_WeakArrayList_c721,
    pub capacity_: u32,
    pub length_: u32,
    pub flexible_array_member_data_: [TaggedMember_MaybeObject; 0],
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn CapacityForLength(length: u32) -> u32 { length.wrapping_add((length / 2).max(2)) }

    /// Maximal allowed length, in number of elements. Chosen s.t. the byte size
    /// fits into a Smi which is necessary for being able to create a free space
    /// filler.
    /// TODO(jgruber): The kMaxLength could be larger (`(Smi::kMaxValue -
    /// sizeof(Header)) / kElementSize`), but our tests rely on a
    /// smaller maximum to avoid timeouts.
    pub const kMaxCapacity: u32 = kMaxFixedArrayCapacity;

    pub const kCapacityOffset: u32 = size_of::<HeapObject>() as u32;

    pub const kLengthOffset: u32 = Self::kCapacityOffset + kUInt32Size as u32;

    pub const kHeaderSize: u32 = Self::kLengthOffset + kUInt32Size as u32;

    #[inline]
    pub unsafe fn OffsetOfDataStart_WeakArrayList() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_MaybeObject; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_MaybeObject; 0] {
        &raw mut (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn SizeForCapacity(capacity: u32) -> i32 {
        TaggedArrayBase_WeakArrayList_c721::internal_SizeFor_i32_d5725(capacity as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayList_Iterator_ {
    pub index_: u32,
    pub array_: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>,
}

impl WeakArrayList_Iterator_ {
    #[inline]
    pub unsafe fn new(array: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>) -> Self {
        Self { index_: 0, array_: array }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayList {
    pub base: TaggedArrayBase_ArrayList_Object_HeapObject,
    pub capacity_: u32,
    pub length_: u32,
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

impl ArrayList {
    pub const kMapRootIndex: RootIndex = root_index::kArrayListMap;

    #[inline]
    pub unsafe fn OffsetOfDataStart_ArrayList() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_Object; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_Object; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}
