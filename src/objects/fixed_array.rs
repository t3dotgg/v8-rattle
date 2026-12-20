// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-array-inl.h, src/objects/fixed-array.cc, src/objects/fixed-array.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::strong_alias::{SafeHeapObjectSize, op_eq_SafeHeapObjectSize_ref};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, AllocationType, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, allocation_type,
    kAcquireLoad, kMaxRegularHeapObjectSize, kRelaxedLoad, kRelaxedStore, kTaggedAligned, kTaggedSize, kUInt32Size,
};
use crate::src::copies::base::logging::{CmpGTImpl_u32_i32, CmpLEImpl_u32_u32};
use crate::src::copies::lib::__optional::optional::optional_DisallowGarbageCollection;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle_ArrayList, DirectHandle_FixedArray, DirectHandle_Object, DirectHandle_WeakArrayList, Handle_ArrayList,
    Handle_ClosureFeedbackCellArray, Handle_FixedArray, Handle_ObjectBoilerplateDescription,
    Handle_ProtectedFixedArray, Handle_ProtectedWeakFixedArray, Handle_RegExpMatchInfo, Handle_ScriptContextTable,
    Handle_TrustedFixedArray, Handle_TrustedWeakFixedArray, Handle_WeakArrayList, Handle_WeakFixedArray,
    Handle_WeakHomomorphicFixedArray, handle_ArrayList, handle_ArrayList_LocalIsolate_ptr,
    handle_ClosureFeedbackCellArray, handle_FixedArray, handle_FixedArray_LocalIsolate_ptr,
    handle_ObjectBoilerplateDescription, handle_ObjectBoilerplateDescription_LocalIsolate_ptr,
    handle_ProtectedFixedArray, handle_ProtectedFixedArray_LocalIsolate_ptr, handle_ProtectedWeakFixedArray,
    handle_ProtectedWeakFixedArray_LocalIsolate_ptr, handle_RegExpMatchInfo, handle_ScriptContextTable,
    handle_TrustedFixedArray, handle_TrustedFixedArray_LocalIsolate_ptr, handle_TrustedWeakFixedArray,
    handle_TrustedWeakFixedArray_LocalIsolate_ptr, handle_WeakFixedArray, handle_WeakFixedArray_LocalIsolate_ptr,
    handle_WeakHomomorphicFixedArray,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Object, MaybeObjectDirectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::json::json_parser::{JsonParser_u16_BuildJsonArray_Lambda_1043, JsonParser_u8_BuildJsonArray_Lambda_1043};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::casting::{
    Cast_0a4e, Cast_ArrayList_5ae0, Cast_ArrayList_ArrayList_Handle, Cast_FixedArray_1fa8,
    Cast_FixedArray_FixedArray_Handle, Cast_Map_Object_Tagged, Cast_WeakFixedArray_b46a, TrustedCast_1668,
    TrustedCast_2521, TrustedCast_361a, TrustedCast_9a47, UncheckedCast_1d40, UncheckedCast_3716, UncheckedCast_67ec,
    UncheckedCast_8110, UncheckedCast_ArrayList_HeapObject_Tagged_HeapObject,
    UncheckedCast_FixedArray_HeapObject_Tagged_HeapObject,
    UncheckedCast_ProtectedFixedArray_HeapObject_Tagged_HeapObject,
    UncheckedCast_RegExpMatchInfo_HeapObject_Tagged_HeapObject,
    UncheckedCast_ScriptContextTable_HeapObject_Tagged_HeapObject,
    UncheckedCast_TrustedFixedArray_HeapObject_Tagged_HeapObject,
    UncheckedCast_TrustedWeakFixedArray_HeapObject_Tagged_HeapObject,
    UncheckedCast_WeakFixedArray_HeapObject_Tagged_HeapObject,
};
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::contexts::ScriptContextTable;
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase, kMaxFixedArrayCapacity};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::maybe_object::ClearedValue;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::IsTheHole;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::slots::{MemsetTagged_CompressedMaybeObjectSlot, MemsetTagged_CompressedObjectSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_8d14, Tagged_ArrayList, Tagged_Context, Tagged_FeedbackCell, Tagged_FixedArray, Tagged_HeapObject,
    Tagged_MaybeObject, Tagged_Object, Tagged_RegExpMatchInfo, Tagged_ScriptContextTable, Tagged_Smi,
    Tagged_TrustedFixedArray, Tagged_Union_Smi_TrustedObject, Tagged_WeakArrayList, Tagged_WeakFixedArray,
};
use crate::src::objects::tagged_field::{
    TaggedMember_0f9b, TaggedMember_Context, TaggedMember_FeedbackCell, TaggedMember_MaybeObject, TaggedMember_Object,
    TaggedMember_Smi, TaggedMember_b24f,
};
use crate::src::objects::tagged_impl::TaggedImpl_0_u32;
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots, RootIndex, RootsTable, root_index};
use std::mem::offset_of;

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> Tagged_Object {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::Relaxed_Load(
            (ArrayList::objects_const(Self::derived_const(this)) as *const TaggedMember_Object).offset(index as isize),
        )
    }
}

impl TaggedArrayBase_ebc1 {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> Tagged_FeedbackCell {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_FeedbackCell::Relaxed_Load(
            (ClosureFeedbackCellArray::objects_const(Self::derived_const(this)) as *const TaggedMember_FeedbackCell)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> Tagged_Object {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::Relaxed_Load(
            (FixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_Object).offset(index as isize),
        )
    }
}

impl TaggedArrayBase_bc34 {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> Tagged_Object {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::Relaxed_Load(
            (ObjectBoilerplateDescription::objects_const(Self::derived_const(this)) as *const TaggedMember_Object)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> Tagged_Union_Smi_TrustedObject {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_b24f::Relaxed_Load(
            (ProtectedFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_b24f)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_0a70 {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> Tagged_8d14 {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_0f9b::Relaxed_Load(
            (ProtectedWeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_0f9b)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> Tagged_Smi {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Smi::Relaxed_Load(
            (RegExpMatchInfo::objects_const(Self::derived_const(this)) as *const TaggedMember_Smi)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> Tagged_Context {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Context::Relaxed_Load(
            (ScriptContextTable::objects_const(Self::derived_const(this)) as *const TaggedMember_Context)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> Tagged_Object {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::Relaxed_Load(
            (TrustedFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_Object)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_6b0d {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> Tagged_MaybeObject {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_MaybeObject::Relaxed_Load(
            (TrustedWeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> Tagged_MaybeObject {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_MaybeObject::Relaxed_Load(
            (WeakArrayList::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> Tagged_MaybeObject {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_MaybeObject::Relaxed_Load(
            (WeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn get_RelaxedLoadTag(this: *const Self, index: u32, p2: RelaxedLoadTag) -> Tagged_Object {
        TaggedMember_Object::Relaxed_Load(
            (FixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_Object).offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn get_AcquireLoadTag(this: *const Self, index: u32, p2: AcquireLoadTag) -> Tagged_Object {
        TaggedMember_Object::Acquire_Load(
            (FixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_Object).offset(index as isize),
        )
    }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn get_AcquireLoadTag(this: *const Self, index: u32, p2: AcquireLoadTag) -> Tagged_Context {
        TaggedMember_Context::Acquire_Load(
            (ScriptContextTable::objects_const(Self::derived_const(this)) as *const TaggedMember_Context)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline]
    pub unsafe fn get_AcquireLoadTag(this: *const Self, index: u32, p2: AcquireLoadTag) -> Tagged_MaybeObject {
        TaggedMember_MaybeObject::Acquire_Load(
            (WeakArrayList::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn get_AcquireLoadTag(this: *const Self, index: u32, p2: AcquireLoadTag) -> Tagged_MaybeObject {
        TaggedMember_MaybeObject::Acquire_Load(
            (WeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize),
        )
    }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: Tagged_Object, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::Relaxed_Store(
            (ArrayList::objects(Self::derived(this)) as *mut TaggedMember_Object).offset(index as isize),
            &raw mut (*Self::derived(this)).base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_ebc1 {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: Tagged_FeedbackCell, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_FeedbackCell::Relaxed_Store(
            (ClosureFeedbackCellArray::objects(Self::derived(this)) as *mut TaggedMember_FeedbackCell)
                .offset(index as isize),
            &raw mut (*Self::derived(this)).base.base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: Tagged_Object, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::Relaxed_Store(
            (FixedArray::objects(Self::derived(this)) as *mut TaggedMember_Object).offset(index as isize),
            &raw mut (*Self::derived(this)).base.base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_bc34 {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: Tagged_Object, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::Relaxed_Store(
            (ObjectBoilerplateDescription::objects(Self::derived(this)) as *mut TaggedMember_Object)
                .offset(index as isize),
            &raw mut (*Self::derived(this)).base.base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: Tagged_Union_Smi_TrustedObject, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_b24f::Relaxed_Store(
            (ProtectedFixedArray::objects(Self::derived(this)) as *mut TaggedMember_b24f).offset(index as isize),
            &raw mut (*Self::derived(this)).base.base.base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_0a70 {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: Tagged_8d14, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_0f9b::Relaxed_Store(
            (ProtectedWeakFixedArray::objects(Self::derived(this)) as *mut TaggedMember_0f9b).offset(index as isize),
            &raw mut (*Self::derived(this)).base.base.base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: Tagged_Smi, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Smi::Relaxed_Store(
            (RegExpMatchInfo::objects(Self::derived(this)) as *mut TaggedMember_Smi).offset(index as isize),
            &raw mut (*Self::derived(this)).base.base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: Tagged_Object, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_Object::Relaxed_Store(
            (TrustedFixedArray::objects(Self::derived(this)) as *mut TaggedMember_Object).offset(index as isize),
            &raw mut (*Self::derived(this)).base.base.base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_6b0d {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_MaybeObject::Relaxed_Store(
            (TrustedWeakFixedArray::objects(Self::derived(this)) as *mut TaggedMember_MaybeObject)
                .offset(index as isize),
            &raw mut (*Self::derived(this)).base.base.base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_MaybeObject::Relaxed_Store(
            (WeakFixedArray::objects(Self::derived(this)) as *mut TaggedMember_MaybeObject).offset(index as isize),
            &raw mut (*Self::derived(this)).base.base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_56cf {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        // TODO(jgruber): This tag-less overload shouldn't be relaxed.
        TaggedMember_MaybeObject::Relaxed_Store(
            (WeakHomomorphicFixedArray::objects(Self::derived(this)) as *mut TaggedMember_MaybeObject)
                .offset(index as isize),
            &raw mut (*Self::derived(this)).base.base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn set_Object_enable_if_0(this: *mut Self, index: u32, value: Tagged_Smi) {
        Self::set(this, index, Tagged_Object::new_TaggedImpl_1_usize(value.base), SKIP_WRITE_BARRIER);
    }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn set_85c2(this: *mut Self, index: u32, value: Tagged_Smi) {
        Self::set(this, index, Tagged_Union_Smi_TrustedObject::new_Smi(value), SKIP_WRITE_BARRIER);
    }
}

impl TaggedArrayBase_0a70 {
    #[inline]
    pub unsafe fn set_536f(this: *mut Self, index: u32, value: Tagged_Smi) {
        Self::set(this, index, Tagged_8d14::new_Smi(value), SKIP_WRITE_BARRIER);
    }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn set_Object_enable_if_0(this: *mut Self, index: u32, value: Tagged_Smi) {
        Self::set(this, index, Tagged_Object::new_TaggedImpl_1_usize(value.base), SKIP_WRITE_BARRIER);
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn set_MaybeObject_enable_if_0(this: *mut Self, index: u32, value: Tagged_Smi) {
        Self::set(this, index, Tagged_MaybeObject::new_Smi(value), SKIP_WRITE_BARRIER);
    }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline]
    pub unsafe fn set(
        this: *mut Self,
        index: u32,
        value: Tagged_MaybeObject,
        tag: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_MaybeObject::Relaxed_Store(
            (WeakArrayList::objects(Self::derived(this)) as *mut TaggedMember_MaybeObject).offset(index as isize),
            &raw mut (*Self::derived(this)).base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn set(
        this: *mut Self,
        index: u32,
        value: Tagged_Context,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Context::Release_Store(
            (ScriptContextTable::objects(Self::derived(this)) as *mut TaggedMember_Context).offset(index as isize),
            &raw mut (*Self::derived(this)).base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline]
    pub unsafe fn set_ReleaseStoreTag(
        this: *mut Self,
        index: u32,
        value: Tagged_MaybeObject,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_MaybeObject::Release_Store(
            (WeakArrayList::objects(Self::derived(this)) as *mut TaggedMember_MaybeObject).offset(index as isize),
            &raw mut (*Self::derived(this)).base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn set_ReleaseStoreTag(
        this: *mut Self,
        index: u32,
        value: Tagged_MaybeObject,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_MaybeObject::Release_Store(
            (WeakFixedArray::objects(Self::derived(this)) as *mut TaggedMember_MaybeObject).offset(index as isize),
            &raw mut (*Self::derived(this)).base.base.base,
            value,
            mode,
        );
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn MoveElements(
        isolate: *mut Isolate,
        dst: Tagged_FixedArray,
        dst_index: u32,
        src: Tagged_FixedArray,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (FixedArray::objects(dst.op_arrow()) as *mut TaggedMember_Object).offset(dst_index as isize)
                as *const TaggedImpl_0_u32,
        );
        let src_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (FixedArray::objects(src.op_arrow()) as *mut TaggedMember_Object).offset(src_index as isize)
                as *const TaggedImpl_0_u32,
        );
        Heap::MoveRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn CopyElements(
        isolate: *mut Isolate,
        dst: Tagged_ArrayList,
        dst_index: u32,
        src: Tagged_ArrayList,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ArrayList::objects(dst.op_arrow()) as *mut TaggedMember_Object).offset(dst_index as isize)
                as *const TaggedImpl_0_u32,
        );
        let src_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ArrayList::objects(src.op_arrow()) as *mut TaggedMember_Object).offset(src_index as isize)
                as *const TaggedImpl_0_u32,
        );
        Heap::CopyRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn CopyElements(
        isolate: *mut Isolate,
        dst: Tagged_FixedArray,
        dst_index: u32,
        src: Tagged_FixedArray,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (FixedArray::objects(dst.op_arrow()) as *mut TaggedMember_Object).offset(dst_index as isize)
                as *const TaggedImpl_0_u32,
        );
        let src_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (FixedArray::objects(src.op_arrow()) as *mut TaggedMember_Object).offset(src_index as isize)
                as *const TaggedImpl_0_u32,
        );
        Heap::CopyRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn CopyElements(
        isolate: *mut Isolate,
        dst: Tagged_RegExpMatchInfo,
        dst_index: u32,
        src: Tagged_RegExpMatchInfo,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (RegExpMatchInfo::objects(dst.op_arrow()) as *mut TaggedMember_Smi).offset(dst_index as isize)
                as *const TaggedImpl_0_u32,
        );
        let src_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (RegExpMatchInfo::objects(src.op_arrow()) as *mut TaggedMember_Smi).offset(src_index as isize)
                as *const TaggedImpl_0_u32,
        );
        Heap::CopyRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn CopyElements(
        isolate: *mut Isolate,
        dst: Tagged_ScriptContextTable,
        dst_index: u32,
        src: Tagged_ScriptContextTable,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ScriptContextTable::objects(dst.op_arrow()) as *mut TaggedMember_Context).offset(dst_index as isize)
                as *const TaggedImpl_0_u32,
        );
        let src_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ScriptContextTable::objects(src.op_arrow()) as *mut TaggedMember_Context).offset(src_index as isize)
                as *const TaggedImpl_0_u32,
        );
        Heap::CopyRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn CopyElements(
        isolate: *mut Isolate,
        dst: Tagged_TrustedFixedArray,
        dst_index: u32,
        src: Tagged_TrustedFixedArray,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (TrustedFixedArray::objects(dst.op_arrow()) as *mut TaggedMember_Object).offset(dst_index as isize)
                as *const TaggedImpl_0_u32,
        );
        let src_slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (TrustedFixedArray::objects(src.op_arrow()) as *mut TaggedMember_Object).offset(src_index as isize)
                as *const TaggedImpl_0_u32,
        );
        Heap::CopyRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline]
    pub unsafe fn CopyElements(
        isolate: *mut Isolate,
        dst: Tagged_WeakArrayList,
        dst_index: u32,
        src: Tagged_WeakArrayList,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakArrayList::objects(dst.op_arrow()) as *mut TaggedMember_MaybeObject).offset(dst_index as isize)
                as *const TaggedImpl_0_u32,
        );
        let src_slot = CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakArrayList::objects(src.op_arrow()) as *mut TaggedMember_MaybeObject).offset(src_index as isize)
                as *const TaggedImpl_0_u32,
        );
        Heap::CopyRange_CompressedMaybeObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn CopyElements(
        isolate: *mut Isolate,
        dst: Tagged_WeakFixedArray,
        dst_index: u32,
        src: Tagged_WeakFixedArray,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakFixedArray::objects(dst.op_arrow()) as *mut TaggedMember_MaybeObject).offset(dst_index as isize)
                as *const TaggedImpl_0_u32,
        );
        let src_slot = CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakFixedArray::objects(src.op_arrow()) as *mut TaggedMember_MaybeObject).offset(src_index as isize)
                as *const TaggedImpl_0_u32,
        );
        Heap::CopyRange_CompressedMaybeObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len, mode);
    }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn RightTrim(this: *mut Self, isolate: *mut Isolate, new_capacity: u32) {
        let old_capacity = *SafeHeapObjectSize::base_value_a903e(&mut Self::capacity(this));
        let _cmp = CmpGTImpl_u32_i32(new_capacity, 0);
        rt::check!(_cmp, V8_Fatal, c"new_capacity > 0");
        let _cmp = CmpLEImpl_u32_u32(new_capacity, old_capacity);
        rt::check!(_cmp, V8_Fatal, c"new_capacity <= old_capacity");
        if new_capacity == old_capacity {
            return;
        }
        Heap::RightTrimArray_ArrayList(
            Isolate::heap(isolate),
            Cast_ArrayList_5ae0(this, SourceLocation::CurrentIfDebug()),
            new_capacity,
            old_capacity,
        );
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn RightTrim(this: *mut Self, isolate: *mut Isolate, new_capacity: u32) {
        let old_capacity = *SafeHeapObjectSize::base_value_a903e(&mut Self::capacity(this));
        let _cmp = CmpGTImpl_u32_i32(new_capacity, 0);
        rt::check!(_cmp, V8_Fatal, c"new_capacity > 0");
        let _cmp = CmpLEImpl_u32_u32(new_capacity, old_capacity);
        rt::check!(_cmp, V8_Fatal, c"new_capacity <= old_capacity");
        if new_capacity == old_capacity {
            return;
        }
        Heap::RightTrimArray_FixedArray(
            Isolate::heap(isolate),
            Cast_FixedArray_1fa8(this, SourceLocation::CurrentIfDebug()),
            new_capacity,
            old_capacity,
        );
    }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    // Due to right-trimming (which creates a filler object before publishing the
    // length through a release-store, see Heap::RightTrimArray), concurrent
    // visitors need to read the length with acquire semantics.
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(
            *SafeHeapObjectSize::base_value_a903e(&mut Self::capacity_AcquireLoadTag(this, kAcquireLoad)) as i32
        )
    }
}

impl TaggedArrayBase_ebc1 {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(*SafeHeapObjectSize::base_value_a903e(&mut Self::capacity(this, kAcquireLoad)) as i32)
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(
            *SafeHeapObjectSize::base_value_a903e(&mut Self::capacity_AcquireLoadTag(this, kAcquireLoad)) as i32
        )
    }
}

impl TaggedArrayBase_bc34 {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(
            *SafeHeapObjectSize::base_value_a903e(&mut Self::capacity_AcquireLoadTag(this, kAcquireLoad)) as i32
        )
    }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(*SafeHeapObjectSize::base_value_a903e(&mut Self::capacity(this, kAcquireLoad)) as i32)
    }
}

impl TaggedArrayBase_0a70 {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(*SafeHeapObjectSize::base_value_a903e(&mut Self::capacity(this, kAcquireLoad)) as i32)
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(
            *SafeHeapObjectSize::base_value_a903e(&mut Self::capacity_AcquireLoadTag(this, kAcquireLoad)) as i32
        )
    }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(
            *SafeHeapObjectSize::base_value_a903e(&mut Self::capacity_AcquireLoadTag(this, kAcquireLoad)) as i32
        )
    }
}

impl TaggedArrayBase_bd90 {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(*SafeHeapObjectSize::base_value_a903e(&mut Self::capacity(this, kAcquireLoad)) as i32)
    }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(*SafeHeapObjectSize::base_value_a903e(&mut Self::capacity(this, kAcquireLoad)) as i32)
    }
}

impl TaggedArrayBase_6b0d {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(*SafeHeapObjectSize::base_value_a903e(&mut Self::capacity(this, kAcquireLoad)) as i32)
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(*SafeHeapObjectSize::base_value_a903e(&mut Self::capacity(this, kAcquireLoad)) as i32)
    }
}

impl TaggedArrayBase_56cf {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(*SafeHeapObjectSize::base_value_a903e(&mut Self::capacity(this, kAcquireLoad)) as i32)
    }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn RawFieldOfFirstElement(this: *const Self) -> CompressedObjectSlot {
        Self::RawFieldOfElementAt(this, 0)
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn RawFieldOfFirstElement(this: *const Self) -> CompressedObjectSlot {
        Self::RawFieldOfElementAt(this, 0)
    }
}

impl TaggedArrayBase_bc34 {
    #[inline]
    pub unsafe fn RawFieldOfFirstElement(this: *const Self) -> CompressedObjectSlot {
        Self::RawFieldOfElementAt(this, 0)
    }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn RawFieldOfFirstElement(this: *const Self) -> CompressedObjectSlot {
        Self::RawFieldOfElementAt(this, 0)
    }
}

impl TaggedArrayBase_0a70 {
    #[inline]
    pub unsafe fn RawFieldOfFirstElement(this: *const Self) -> CompressedMaybeObjectSlot {
        Self::RawFieldOfElementAt(this, 0)
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn RawFieldOfFirstElement(this: *const Self) -> CompressedObjectSlot {
        Self::RawFieldOfElementAt(this, 0)
    }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn RawFieldOfFirstElement(this: *const Self) -> CompressedObjectSlot {
        Self::RawFieldOfElementAt(this, 0)
    }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn RawFieldOfFirstElement(this: *const Self) -> CompressedObjectSlot {
        Self::RawFieldOfElementAt(this, 0)
    }
}

impl TaggedArrayBase_6b0d {
    #[inline]
    pub unsafe fn RawFieldOfFirstElement(this: *const Self) -> CompressedMaybeObjectSlot {
        Self::RawFieldOfElementAt(this, 0)
    }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline]
    pub unsafe fn RawFieldOfFirstElement(this: *const Self) -> CompressedMaybeObjectSlot {
        Self::RawFieldOfElementAt(this, 0)
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn RawFieldOfFirstElement(this: *const Self) -> CompressedMaybeObjectSlot {
        Self::RawFieldOfElementAt(this, 0)
    }
}

impl TaggedArrayBase_56cf {
    #[inline]
    pub unsafe fn RawFieldOfFirstElement(this: *const Self) -> CompressedMaybeObjectSlot {
        Self::RawFieldOfElementAt(this, 0)
    }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ArrayList::objects_const(Self::derived_const(this)) as *const TaggedMember_Object).offset(index as isize)
                as *const TaggedImpl_0_u32,
        )
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (FixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_Object).offset(index as isize)
                as *const TaggedImpl_0_u32,
        )
    }
}

impl TaggedArrayBase_bc34 {
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ObjectBoilerplateDescription::objects_const(Self::derived_const(this)) as *const TaggedMember_Object)
                .offset(index as isize) as *const TaggedImpl_0_u32,
        )
    }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ProtectedFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_b24f)
                .offset(index as isize) as *const TaggedImpl_0_u32,
        )
    }
}

impl TaggedArrayBase_0a70 {
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *const Self, index: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ProtectedWeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_0f9b)
                .offset(index as isize) as *const TaggedImpl_0_u32,
        )
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (RegExpMatchInfo::objects_const(Self::derived_const(this)) as *const TaggedMember_Smi)
                .offset(index as isize) as *const TaggedImpl_0_u32,
        )
    }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (ScriptContextTable::objects_const(Self::derived_const(this)) as *const TaggedMember_Context)
                .offset(index as isize) as *const TaggedImpl_0_u32,
        )
    }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *const Self, index: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (TrustedFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_Object)
                .offset(index as isize) as *const TaggedImpl_0_u32,
        )
    }
}

impl TaggedArrayBase_6b0d {
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *const Self, index: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (TrustedWeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize) as *const TaggedImpl_0_u32,
        )
    }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *const Self, index: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakArrayList::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize) as *const TaggedImpl_0_u32,
        )
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *const Self, index: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize) as *const TaggedImpl_0_u32,
        )
    }
}

impl TaggedArrayBase_56cf {
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *const Self, index: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new_TaggedImpl_0_u32_ptr(
            (WeakHomomorphicFixedArray::objects_const(Self::derived_const(this)) as *const TaggedMember_MaybeObject)
                .offset(index as isize) as *const TaggedImpl_0_u32,
        )
    }
}

impl FixedArray {
    // static
    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_FixedArray {
        if length > FixedArrayBase::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_FixedArray::new_ReadOnly_FixedArray(RootsTable::empty_fixed_array(Isolate::roots_table(
                isolate,
            )));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = Cast_FixedArray_FixedArray_Handle(
            TaggedArrayBase_FixedArray_Object::Allocate_Isolate(isolate, length, &raw mut no_gc, allocation, hint),
            SourceLocation::CurrentIfDebug(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
                result.op_deref().op_arrow() as *const TaggedArrayBase_FixedArray_Object
            )
            .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(roots.undefined_value()),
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
    ) -> Handle_FixedArray {
        if length > FixedArrayBase::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_FixedArray::new_ReadOnly_FixedArray(RootsTable::empty_fixed_array(
                LocalIsolate::roots_table(isolate),
            ));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = Cast_FixedArray_FixedArray_Handle(
            TaggedArrayBase_FixedArray_Object::Allocate_LocalIsolate(isolate, length, &raw mut no_gc, allocation, hint),
            SourceLocation::CurrentIfDebug(),
        );
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
                result.op_deref().op_arrow() as *const TaggedArrayBase_FixedArray_Object
            )
            .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(roots.undefined_value()),
            length as usize,
        );
        result
    }

    // static
    #[inline]
    pub unsafe fn internal_New_Isolate_Lambda_Isolate_ptr_u32_Lambda_AllocationType_Allocatio_580e8(
        isolate: *mut Isolate,
        length: u32,
        elements_callback: JsonParser_u8_BuildJsonArray_Lambda_1043,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_FixedArray {
        if length > FixedArrayBase::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_FixedArray::new_ReadOnly_FixedArray(RootsTable::empty_fixed_array(Isolate::roots_table(
                isolate,
            )));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = Cast_FixedArray_FixedArray_Handle(
            TaggedArrayBase_FixedArray_Object::Allocate_Isolate(isolate, length, &raw mut no_gc, allocation, hint),
            SourceLocation::CurrentIfDebug(),
        );
        let write_barrier: WriteBarrierMode =
            if allocation == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        for i in 0..length {
            TaggedArrayBase_FixedArray_Object::set(
                result.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                JsonParser_u8_BuildJsonArray_Lambda_1043::call(&raw const elements_callback, i),
                write_barrier,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn internal_New_Isolate_Lambda_Isolate_ptr_u32_Lambda_AllocationType_Allocatio_bb9f8(
        isolate: *mut Isolate,
        length: u32,
        elements_callback: JsonParser_u16_BuildJsonArray_Lambda_1043,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_FixedArray {
        if length > FixedArrayBase::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_FixedArray::new_ReadOnly_FixedArray(RootsTable::empty_fixed_array(Isolate::roots_table(
                isolate,
            )));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = Cast_FixedArray_FixedArray_Handle(
            TaggedArrayBase_FixedArray_Object::Allocate_Isolate(isolate, length, &raw mut no_gc, allocation, hint),
            SourceLocation::CurrentIfDebug(),
        );
        let write_barrier: WriteBarrierMode =
            if allocation == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        for i in 0..length {
            TaggedArrayBase_FixedArray_Object::set(
                result.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                JsonParser_u16_BuildJsonArray_Lambda_1043::call(&raw const elements_callback, i),
                write_barrier,
            );
        }
        result
    }
}

impl TrustedFixedArray {
    // static
    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle_TrustedFixedArray {
        if capacity > Self::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = TrustedCast_361a(
            TaggedArrayBase_bb52::Allocate_Isolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_bb52::RawFieldOfFirstElement(result.op_deref().op_arrow() as *const TaggedArrayBase_bb52)
                .base,
            Tagged_MaybeObject::new_Smi(Smi::zero()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle_TrustedFixedArray {
        if capacity > Self::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = TrustedCast_361a(
            TaggedArrayBase_bb52::Allocate_LocalIsolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_bb52::RawFieldOfFirstElement(result.op_deref().op_arrow() as *const TaggedArrayBase_bb52)
                .base,
            Tagged_MaybeObject::new_Smi(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl ProtectedFixedArray {
    // static
    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, capacity: u32) -> Handle_ProtectedFixedArray {
        if capacity > Self::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = TrustedCast_1668(
            TaggedArrayBase_a8fc::Allocate_Isolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation_type::kTrusted,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_a8fc::RawFieldOfFirstElement(result.op_deref().op_arrow() as *const TaggedArrayBase_a8fc)
                .base,
            Tagged_MaybeObject::new_Smi(Smi::zero()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(isolate: *mut LocalIsolate, capacity: u32) -> Handle_ProtectedFixedArray {
        if capacity > Self::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = TrustedCast_1668(
            TaggedArrayBase_a8fc::Allocate_LocalIsolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation_type::kTrusted,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_a8fc::RawFieldOfFirstElement(result.op_deref().op_arrow() as *const TaggedArrayBase_a8fc)
                .base,
            Tagged_MaybeObject::new_Smi(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_ArrayList {
        let xs = UncheckedCast_ArrayList_HeapObject_Tagged_HeapObject(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(roots.object_at(ArrayList::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_ArrayList(xs, isolate)
    }

    pub unsafe fn Allocate_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_ArrayList {
        let xs = UncheckedCast_ArrayList_HeapObject_Tagged_HeapObject(FactoryBase_LocalFactory::AllocateRawArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(roots.object_at(ArrayList::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_LocalIsolate(
            &raw mut (*xs.op_arrow()).base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_ArrayList_LocalIsolate_ptr(xs, isolate)
    }
}

impl TaggedArrayBase_ebc1 {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_ClosureFeedbackCellArray {
        let xs = UncheckedCast_67ec(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(
            roots.object_at(ClosureFeedbackCellArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_ClosureFeedbackCellArray(xs, isolate)
    }
}

impl TaggedArrayBase_FixedArray_Object {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_FixedArray {
        let xs = UncheckedCast_FixedArray_HeapObject_Tagged_HeapObject(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(roots.object_at(FixedArray::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_FixedArray(xs, isolate)
    }

    pub unsafe fn Allocate_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_FixedArray {
        let xs = UncheckedCast_FixedArray_HeapObject_Tagged_HeapObject(FactoryBase_LocalFactory::AllocateRawArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(roots.object_at(FixedArray::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_LocalIsolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_FixedArray_LocalIsolate_ptr(xs, isolate)
    }
}

impl TaggedArrayBase_bc34 {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_ObjectBoilerplateDescription {
        let xs = UncheckedCast_3716(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(
            roots.object_at(ObjectBoilerplateDescription::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_ObjectBoilerplateDescription(xs, isolate)
    }

    pub unsafe fn Allocate_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_ObjectBoilerplateDescription {
        let xs = UncheckedCast_3716(FactoryBase_LocalFactory::AllocateRawArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(
            roots.object_at(ObjectBoilerplateDescription::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation_LocalIsolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_ObjectBoilerplateDescription_LocalIsolate_ptr(xs, isolate)
    }
}

impl TaggedArrayBase_a8fc {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_ProtectedFixedArray {
        let xs = UncheckedCast_ProtectedFixedArray_HeapObject_Tagged_HeapObject(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(
            roots.object_at(ProtectedFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_ProtectedFixedArray(xs, isolate)
    }

    pub unsafe fn Allocate_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_ProtectedFixedArray {
        let xs =
            UncheckedCast_ProtectedFixedArray_HeapObject_Tagged_HeapObject(FactoryBase_LocalFactory::AllocateRawArray(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                Self::SizeFor(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(
            roots.object_at(ProtectedFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation_LocalIsolate(
            &raw mut (*xs.op_arrow()).base.base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_ProtectedFixedArray_LocalIsolate_ptr(xs, isolate)
    }
}

impl TaggedArrayBase_0a70 {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_ProtectedWeakFixedArray {
        let xs = UncheckedCast_1d40(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(
            roots.object_at(ProtectedWeakFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_ProtectedWeakFixedArray(xs, isolate)
    }

    pub unsafe fn Allocate_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_ProtectedWeakFixedArray {
        let xs = UncheckedCast_1d40(FactoryBase_LocalFactory::AllocateRawArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(
            roots.object_at(ProtectedWeakFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation_LocalIsolate(
            &raw mut (*xs.op_arrow()).base.base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_ProtectedWeakFixedArray_LocalIsolate_ptr(xs, isolate)
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_RegExpMatchInfo {
        let xs = UncheckedCast_RegExpMatchInfo_HeapObject_Tagged_HeapObject(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map =
            Cast_Map_Object_Tagged(roots.object_at(RegExpMatchInfo::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_RegExpMatchInfo(xs, isolate)
    }
}

impl TaggedArrayBase_442b {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_ScriptContextTable {
        let xs = UncheckedCast_ScriptContextTable_HeapObject_Tagged_HeapObject(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(
            roots.object_at(ScriptContextTable::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_ScriptContextTable(xs, isolate)
    }
}

impl TaggedArrayBase_bb52 {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_TrustedFixedArray {
        let xs = UncheckedCast_TrustedFixedArray_HeapObject_Tagged_HeapObject(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map =
            Cast_Map_Object_Tagged(roots.object_at(TrustedFixedArray::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_TrustedFixedArray(xs, isolate)
    }

    pub unsafe fn Allocate_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_TrustedFixedArray {
        let xs =
            UncheckedCast_TrustedFixedArray_HeapObject_Tagged_HeapObject(FactoryBase_LocalFactory::AllocateRawArray(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                Self::SizeFor(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map =
            Cast_Map_Object_Tagged(roots.object_at(TrustedFixedArray::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_LocalIsolate(
            &raw mut (*xs.op_arrow()).base.base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_TrustedFixedArray_LocalIsolate_ptr(xs, isolate)
    }
}

impl TaggedArrayBase_6b0d {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_TrustedWeakFixedArray {
        let xs =
            UncheckedCast_TrustedWeakFixedArray_HeapObject_Tagged_HeapObject(FactoryBase_Factory::AllocateRawArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                Self::SizeFor(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(
            roots.object_at(TrustedWeakFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_TrustedWeakFixedArray(xs, isolate)
    }

    pub unsafe fn Allocate_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_TrustedWeakFixedArray {
        let xs = UncheckedCast_TrustedWeakFixedArray_HeapObject_Tagged_HeapObject(
            FactoryBase_LocalFactory::AllocateRawArray(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                Self::SizeFor(capacity as i32),
                allocation,
                hint,
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(
            roots.object_at(TrustedWeakFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation_LocalIsolate(
            &raw mut (*xs.op_arrow()).base.base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_TrustedWeakFixedArray_LocalIsolate_ptr(xs, isolate)
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_WeakFixedArray {
        let xs = UncheckedCast_WeakFixedArray_HeapObject_Tagged_HeapObject(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map =
            Cast_Map_Object_Tagged(roots.object_at(WeakFixedArray::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_WeakFixedArray(xs, isolate)
    }

    pub unsafe fn Allocate_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_WeakFixedArray {
        let xs = UncheckedCast_WeakFixedArray_HeapObject_Tagged_HeapObject(FactoryBase_LocalFactory::AllocateRawArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map =
            Cast_Map_Object_Tagged(roots.object_at(WeakFixedArray::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_LocalIsolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_WeakFixedArray_LocalIsolate_ptr(xs, isolate)
    }
}

impl TaggedArrayBase_56cf {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_WeakHomomorphicFixedArray {
        let xs = UncheckedCast_8110(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(capacity as i32),
            allocation,
            hint,
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(
            roots.object_at(WeakHomomorphicFixedArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        Self::set_capacity(xs.op_arrow() as *mut Self, capacity);
        handle_WeakHomomorphicFixedArray(xs, isolate)
    }
}

impl TaggedArrayBase_FixedArray_Object {
    // static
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
}

impl TaggedArrayBase_442b {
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
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_40648((*this).capacity_)
    }

    #[inline]
    pub unsafe fn capacity_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Relaxed_Load_const_u32(&raw const (*this).capacity_))
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_40648((*this).length_)
    }

    #[inline]
    pub unsafe fn ulength(this: *const Self) -> SafeHeapObjectSize { Self::length(this) }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length_ = value; }
}

impl FixedArray {
    #[inline]
    pub unsafe fn is_the_hole(this: *mut Self, isolate: *mut Isolate, index: u32) -> bool {
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(this as *const TaggedArrayBase_FixedArray_Object, index))
    }

    #[inline]
    pub unsafe fn set_the_hole(this: *mut Self, isolate: *mut Isolate, index: u32) {
        Self::set_the_hole_ReadOnlyRoots(this, ReadOnlyRoots::new_Isolate_ptr(isolate), index);
    }

    #[inline]
    pub unsafe fn set_the_hole_ReadOnlyRoots(this: *mut Self, ro_roots: ReadOnlyRoots, index: u32) {
        TaggedArrayBase_FixedArray_Object::set(
            this as *mut TaggedArrayBase_FixedArray_Object,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(ro_roots.the_hole_value().base.base.base),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn FillWithHoles(this: *mut Self, from: u32, to: u32) {
        let roots = GetReadOnlyRoots();
        for i in from..to {
            TaggedArrayBase_FixedArray_Object::set(
                this as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                SKIP_WRITE_BARRIER,
            );
        }
    }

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
            Tagged_FixedArray::new_FixedArray_ptr(this),
            dst_index,
            Tagged_FixedArray::new_FixedArray_ptr(this),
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
        src: Tagged_FixedArray,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_FixedArray_Object::CopyElements(
            isolate,
            Tagged_FixedArray::new_FixedArray_ptr(this),
            dst_index,
            src,
            src_index,
            len,
            mode,
        );
    }

    // static
    #[inline]
    pub unsafe fn Resize(
        isolate: *mut Isolate,
        xs: DirectHandle_FixedArray,
        new_capacity: u32,
        allocation: AllocationType,
        mode: WriteBarrierMode,
    ) -> Handle_FixedArray {
        let ys = Self::New_Isolate(isolate, new_capacity, allocation, AllocationHint::new());
        let elements_to_copy: u32 =
            new_capacity.min(*SafeHeapObjectSize::base_value_a903e(&mut TaggedArrayBase_FixedArray_Object::capacity(
                xs.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            )));
        TaggedArrayBase_FixedArray_Object::CopyElements(
            isolate,
            ys.op_deref(),
            0,
            xs.op_deref(),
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
        TaggedArrayBase_WeakArrayList_c721::SizeFor(*SafeHeapObjectSize::base_value_a903e(
            &mut Self::capacity_RelaxedLoadTag(this, kRelaxedLoad),
        ) as i32)
    }
}

impl WeakFixedArray {
    // static
    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        allocation: AllocationType,
        initial_value: MaybeDirectHandle_Object,
    ) -> Handle_WeakFixedArray {
        let _cmp = CmpLEImpl_u32_u32(capacity, TaggedArrayBase_WeakFixedArray_MaybeObject::kMaxCapacity);
        rt::check!(_cmp, V8_Fatal, c"capacity <= kMaxCapacity");
        if capacity == 0 {
            return Handle_WeakFixedArray::new_ReadOnly_WeakFixedArray(RootsTable::empty_weak_fixed_array(
                Isolate::roots_table(isolate),
            ));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = Cast_WeakFixedArray_b46a(
            TaggedArrayBase_WeakFixedArray_MaybeObject::Allocate_Isolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        MemsetTagged_CompressedMaybeObjectSlot(
            TaggedArrayBase_WeakFixedArray_MaybeObject::RawFieldOfFirstElement(
                result.op_deref().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject
            )
            .base,
            Tagged_MaybeObject::new_Object(if initial_value.is_null() {
                Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base)
            } else {
                initial_value.ToHandleChecked().op_deref()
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
        initial_value: MaybeDirectHandle_Object,
    ) -> Handle_WeakFixedArray {
        let _cmp = CmpLEImpl_u32_u32(capacity, TaggedArrayBase_WeakFixedArray_MaybeObject::kMaxCapacity);
        rt::check!(_cmp, V8_Fatal, c"capacity <= kMaxCapacity");
        if capacity == 0 {
            return Handle_WeakFixedArray::new_ReadOnly_WeakFixedArray(RootsTable::empty_weak_fixed_array(
                LocalIsolate::roots_table(isolate),
            ));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = Cast_WeakFixedArray_b46a(
            TaggedArrayBase_WeakFixedArray_MaybeObject::Allocate_LocalIsolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        MemsetTagged_CompressedMaybeObjectSlot(
            TaggedArrayBase_WeakFixedArray_MaybeObject::RawFieldOfFirstElement(
                result.op_deref().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject
            )
            .base,
            Tagged_MaybeObject::new_Object(if initial_value.is_null() {
                Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base)
            } else {
                initial_value.ToHandleChecked().op_deref()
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
        initial_value: MaybeDirectHandle_Object,
    ) -> Handle_WeakHomomorphicFixedArray {
        let _cmp = CmpLEImpl_u32_u32(capacity, TaggedArrayBase_56cf::kMaxCapacity);
        rt::check!(_cmp, V8_Fatal, c"capacity <= kMaxCapacity");
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = Cast_0a4e(
            TaggedArrayBase_56cf::Allocate_Isolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        MemsetTagged_CompressedMaybeObjectSlot(
            TaggedArrayBase_56cf::RawFieldOfFirstElement(result.op_deref().op_arrow() as *const TaggedArrayBase_56cf)
                .base,
            Tagged_MaybeObject::new_Object(if initial_value.is_null() {
                Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base)
            } else {
                initial_value.ToHandleChecked().op_deref()
            }),
            capacity as usize,
        );
        result
    }
}

impl TrustedWeakFixedArray {
    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, capacity: u32) -> Handle_TrustedWeakFixedArray {
        if capacity > TrustedFixedArray::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = TrustedCast_2521(
            TaggedArrayBase_6b0d::Allocate_Isolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation_type::kTrusted,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_CompressedMaybeObjectSlot(
            TaggedArrayBase_6b0d::RawFieldOfFirstElement(result.op_deref().op_arrow() as *const TaggedArrayBase_6b0d)
                .base,
            Tagged_MaybeObject::new_Smi(Smi::zero()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(isolate: *mut LocalIsolate, capacity: u32) -> Handle_TrustedWeakFixedArray {
        if capacity > TrustedFixedArray::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = TrustedCast_2521(
            TaggedArrayBase_6b0d::Allocate_LocalIsolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation_type::kTrusted,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_CompressedMaybeObjectSlot(
            TaggedArrayBase_6b0d::RawFieldOfFirstElement(result.op_deref().op_arrow() as *const TaggedArrayBase_6b0d)
                .base,
            Tagged_MaybeObject::new_Smi(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl ProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, capacity: u32) -> Handle_ProtectedWeakFixedArray {
        if capacity > TrustedFixedArray::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = TrustedCast_9a47(
            TaggedArrayBase_0a70::Allocate_Isolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation_type::kTrusted,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_CompressedMaybeObjectSlot(
            TaggedArrayBase_0a70::RawFieldOfFirstElement(result.op_deref().op_arrow() as *const TaggedArrayBase_0a70)
                .base,
            Tagged_MaybeObject::new_Smi(Smi::zero()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(isolate: *mut LocalIsolate, capacity: u32) -> Handle_ProtectedWeakFixedArray {
        if capacity > TrustedFixedArray::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(capacity),
            );
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = TrustedCast_9a47(
            TaggedArrayBase_0a70::Allocate_LocalIsolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation_type::kTrusted,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MemsetTagged_CompressedMaybeObjectSlot(
            TaggedArrayBase_0a70::RawFieldOfFirstElement(result.op_deref().op_arrow() as *const TaggedArrayBase_0a70)
                .base,
            Tagged_MaybeObject::new_Smi(Smi::zero()),
            capacity as usize,
        );
        result
    }
}

impl WeakArrayList {
    #[inline]
    pub unsafe fn Get(this: *const Self, index: u32) -> Tagged_MaybeObject {
        TaggedArrayBase_WeakArrayList_c721::get(this as *const TaggedArrayBase_WeakArrayList_c721, index)
    }

    #[inline]
    pub unsafe fn Set_Tagged_MaybeObject(
        this: *mut Self,
        index: u32,
        value: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_WeakArrayList_c721::set(
            this as *mut TaggedArrayBase_WeakArrayList_c721,
            index,
            value,
            kRelaxedStore,
            mode,
        );
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, index: u32, value: Tagged_Smi) {
        Self::Set_Tagged_MaybeObject(this, index, Tagged_MaybeObject::new_Smi(value), SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn CopyElements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: u32,
        src: Tagged_WeakArrayList,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_WeakArrayList_c721::CopyElements(
            isolate,
            Tagged_WeakArrayList::new_WeakArrayList_ptr(this),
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
            let array_len =
                *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length((*this).array_.op_arrow()));
            while (*this).index_ < array_len {
                let item = WeakArrayList::Get((*this).array_.op_arrow(), {
                    let v_1 = (*this).index_;
                    (*this).index_ = v_1.wrapping_add(1);
                    v_1
                });
                if !item.base.IsCleared() {
                    return item.base.GetHeapObjectAssumeWeak();
                }
            }
            (*this).array_ = Tagged_WeakArrayList::new();
        }
        Tagged_HeapObject::new()
    }
}

impl ArrayList {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ as i32 }

    #[inline]
    pub unsafe fn ulength(this: *const Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(Self::length(this) as u32)
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length_ = value; }

    // static
    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        capacity: u32,
        allocation: AllocationType,
    ) -> DirectHandle_ArrayList {
        if capacity == 0 {
            return DirectHandle_ArrayList::new_ReadOnly_ArrayList(RootsTable::empty_array_list(Isolate::roots_table(
                isolate,
            )));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = DirectHandle_ArrayList::new_ArrayList(Cast_ArrayList_ArrayList_Handle(
            TaggedArrayBase_ArrayList_Object_HeapObject::Allocate_Isolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        Self::set_length(result.op_arrow().op_arrow().op_arrow(), 0);
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_ArrayList_Object_HeapObject::RawFieldOfFirstElement(
                result.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            )
            .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(roots.undefined_value()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        capacity: u32,
        allocation: AllocationType,
    ) -> DirectHandle_ArrayList {
        if capacity == 0 {
            return DirectHandle_ArrayList::new_ReadOnly_ArrayList(RootsTable::empty_array_list(
                LocalIsolate::roots_table(isolate),
            ));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = DirectHandle_ArrayList::new_ArrayList(Cast_ArrayList_ArrayList_Handle(
            TaggedArrayBase_ArrayList_Object_HeapObject::Allocate_LocalIsolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        Self::set_length(result.op_arrow().op_arrow().op_arrow(), 0);
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_ArrayList_Object_HeapObject::RawFieldOfFirstElement(
                result.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            )
            .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(roots.undefined_value()),
            capacity as usize,
        );
        result
    }
}

impl FixedArray {
    pub unsafe fn Grow_DirectHandle(
        isolate: *mut Isolate,
        mut array: DirectHandle_FixedArray,
        index: u32,
    ) -> DirectHandle_FixedArray {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        if index >= len {
            let new_capacity = TaggedArrayBase_FixedArray_Object::NewCapacityForIndex(index, len);
            array = DirectHandle_FixedArray::new_FixedArray(Cast_FixedArray_FixedArray_Handle(
                Self::Resize(isolate, array, new_capacity, allocation_type::kYoung, UPDATE_WRITE_BARRIER),
                SourceLocation::CurrentIfDebug(),
            ));
            // TODO(jgruber): This is somewhat subtle - other FixedArray methods
            // use `undefined` as a filler. Make this more explicit.
            Self::FillWithHoles(array.op_arrow().op_arrow().op_arrow(), len, new_capacity);
        }
        array
    }

    pub unsafe fn Grow_Handle(isolate: *mut Isolate, mut array: Handle_FixedArray, index: u32) -> Handle_FixedArray {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*array.op_arrow().op_arrow()).base.base,
        ));
        if index >= len {
            let new_capacity = TaggedArrayBase_FixedArray_Object::NewCapacityForIndex(index, len);
            array = Cast_FixedArray_FixedArray_Handle(
                Self::Resize(
                    isolate,
                    DirectHandle_FixedArray::new_FixedArray(array),
                    new_capacity,
                    allocation_type::kYoung,
                    UPDATE_WRITE_BARRIER,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            // TODO(jgruber): This is somewhat subtle - other FixedArray methods
            // use `undefined` as a filler. Make this more explicit.
            Self::FillWithHoles(array.op_arrow().op_arrow(), len, new_capacity);
        }
        array
    }

    pub unsafe fn SetAndGrow_DirectHandle_DirectHandle_Object(
        isolate: *mut Isolate,
        mut array: DirectHandle_FixedArray,
        index: u32,
        value: DirectHandle_Object,
    ) -> DirectHandle_FixedArray {
        array = Self::Grow_DirectHandle(isolate, array, index);
        TaggedArrayBase_FixedArray_Object::set(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            index,
            value.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        array
    }

    pub unsafe fn SetAndGrow_Handle_DirectHandle_Object(
        isolate: *mut Isolate,
        mut array: Handle_FixedArray,
        index: u32,
        value: DirectHandle_Object,
    ) -> Handle_FixedArray {
        array = Self::Grow_Handle(isolate, array, index);
        TaggedArrayBase_FixedArray_Object::set(
            array.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            index,
            value.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        array
    }

    pub unsafe fn SetAndGrow_DirectHandle(
        isolate: *mut Isolate,
        mut array: DirectHandle_FixedArray,
        index: u32,
        value: Tagged_Smi,
    ) -> DirectHandle_FixedArray {
        array = Self::Grow_DirectHandle(isolate, array, index);
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            index,
            value,
        );
        array
    }

    pub unsafe fn SetAndGrow_Handle(
        isolate: *mut Isolate,
        mut array: Handle_FixedArray,
        index: u32,
        value: Tagged_Smi,
    ) -> Handle_FixedArray {
        array = Self::Grow_Handle(isolate, array, index);
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            array.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            index,
            value,
        );
        array
    }

    pub unsafe fn RightTrim(this: *mut Self, isolate: *mut Isolate, new_capacity: u32) {
        TaggedArrayBase_FixedArray_Object::RightTrim(
            this as *mut TaggedArrayBase_FixedArray_Object,
            isolate,
            new_capacity,
        );
    }

    pub unsafe fn RightTrimOrEmpty_DirectHandle(
        isolate: *mut Isolate,
        array: DirectHandle_FixedArray,
        new_length: u32,
    ) -> DirectHandle_FixedArray {
        if new_length == 0 {
            return DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        Self::RightTrim(array.op_arrow().op_arrow().op_arrow(), isolate, new_length);
        array
    }

    pub unsafe fn RightTrimOrEmpty_Handle(
        isolate: *mut Isolate,
        array: Handle_FixedArray,
        new_length: u32,
    ) -> Handle_FixedArray {
        if new_length == 0 {
            return FactoryBase_Factory::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        }
        Self::RightTrim(array.op_arrow().op_arrow(), isolate, new_length);
        array
    }
}

impl ArrayList {
    // static
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut array: DirectHandle_ArrayList,
        obj: Tagged_Smi,
        allocation: AllocationType,
    ) -> DirectHandle_ArrayList {
        let length = *SafeHeapObjectSize::base_value_a903e(&mut Self::ulength(array.op_arrow().op_arrow().op_arrow()));
        let new_length: u32 = length.wrapping_add(1);
        array = Self::EnsureSpace(isolate, array, new_length, allocation);
        TaggedArrayBase_ArrayList_Object_HeapObject::set(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            length,
            Tagged_Object::new_TaggedImpl_1_usize(obj.base),
            SKIP_WRITE_BARRIER,
        );
        Self::set_length(array.op_arrow().op_arrow().op_arrow(), new_length);
        array
    }

    // static
    pub unsafe fn internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
        isolate: *mut Isolate,
        mut array: DirectHandle_ArrayList,
        obj: DirectHandle_Object,
        allocation: AllocationType,
    ) -> DirectHandle_ArrayList {
        let length = *SafeHeapObjectSize::base_value_a903e(&mut Self::ulength(array.op_arrow().op_arrow().op_arrow()));
        let new_length: u32 = length.wrapping_add(1);
        array = Self::EnsureSpace(isolate, array, new_length, allocation);
        TaggedArrayBase_ArrayList_Object_HeapObject::set(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            length,
            obj.op_deref(),
            TaggedArrayBase_ArrayList_Object_HeapObject::kDefaultMode,
        );
        Self::set_length(array.op_arrow().op_arrow().op_arrow(), new_length);
        array
    }

    // static
    pub unsafe fn internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate: *mut Isolate,
        mut array: DirectHandle_ArrayList,
        obj0: DirectHandle_Object,
        obj1: DirectHandle_Object,
        allocation: AllocationType,
    ) -> DirectHandle_ArrayList {
        let length = *SafeHeapObjectSize::base_value_a903e(&mut Self::ulength(array.op_arrow().op_arrow().op_arrow()));
        let new_length: u32 = length.wrapping_add(2);
        array = Self::EnsureSpace(isolate, array, new_length, allocation);
        TaggedArrayBase_ArrayList_Object_HeapObject::set(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            length,
            obj0.op_deref(),
            TaggedArrayBase_ArrayList_Object_HeapObject::kDefaultMode,
        );
        TaggedArrayBase_ArrayList_Object_HeapObject::set(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            length.wrapping_add(1),
            obj1.op_deref(),
            TaggedArrayBase_ArrayList_Object_HeapObject::kDefaultMode,
        );
        Self::set_length(array.op_arrow().op_arrow().op_arrow(), new_length);
        array
    }

    // static
    pub unsafe fn ToFixedArray(
        isolate: *mut Isolate,
        array: DirectHandle_ArrayList,
        allocation: AllocationType,
    ) -> DirectHandle_FixedArray {
        let length = *SafeHeapObjectSize::base_value_a903e(&mut Self::ulength(array.op_arrow().op_arrow().op_arrow()));
        if length == 0 {
            return DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        let result = DirectHandle_FixedArray::new_FixedArray(FixedArray::New_Isolate(
            isolate,
            length,
            allocation,
            AllocationHint::new(),
        ));
        let no_gc = DisallowGarbageCollection::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut mode,
            &raw mut (*result.op_arrow().op_arrow().op_arrow()).base.base.base,
            no_gc,
        );
        let _mode = rt::guard(&raw mut mode);
        let dst_slot = TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
            result.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            0,
        );
        let src_slot = TaggedArrayBase_ArrayList_Object_HeapObject::RawFieldOfElementAt(
            array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            0,
        );
        Heap::CopyRange_CompressedObjectSlot(
            Isolate::heap(isolate),
            result.op_deref().base,
            dst_slot,
            src_slot,
            length,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        result
    }

    pub unsafe fn RightTrim(this: *mut Self, isolate: *mut Isolate, new_capacity: u32) {
        TaggedArrayBase_ArrayList_Object_HeapObject::RightTrim(
            this as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            isolate,
            new_capacity,
        );
        if new_capacity < *SafeHeapObjectSize::base_value_a903e(&mut Self::ulength(this)) {
            Self::set_length(this, new_capacity);
        }
    }

    // static
    pub unsafe fn EnsureSpace(
        isolate: *mut Isolate,
        array: DirectHandle_ArrayList,
        length: u32,
        allocation: AllocationType,
    ) -> DirectHandle_ArrayList {
        let old_capacity =
            *SafeHeapObjectSize::base_value_a903e(&mut TaggedArrayBase_ArrayList_Object_HeapObject::capacity(
                array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            ));
        if old_capacity >= length {
            return array;
        }
        let old_length =
            *SafeHeapObjectSize::base_value_a903e(&mut Self::ulength(array.op_arrow().op_arrow().op_arrow()));
        // Ensure calculation matches CodeStubAssembler::ArrayListEnsureSpace.
        let new_capacity: u32 = length.wrapping_add((length / 2).max(2));
        let new_array = Self::New_Isolate(isolate, new_capacity, allocation);
        let no_gc = DisallowGarbageCollection::new();
        Self::set_length(new_array.op_arrow().op_arrow().op_arrow(), old_length);
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut mode,
            &raw mut (*new_array.op_arrow().op_arrow().op_arrow()).base.base,
            no_gc,
        );
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBase_ArrayList_Object_HeapObject::CopyElements(
            isolate,
            new_array.op_deref(),
            0,
            array.op_deref(),
            0,
            old_length,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        new_array
    }
}

impl WeakArrayList {
    // static
    pub unsafe fn AddToEnd(
        isolate: *mut Isolate,
        mut array: Handle_WeakArrayList,
        value: MaybeObjectDirectHandle,
    ) -> Handle_WeakArrayList {
        let mut length = *SafeHeapObjectSize::base_value_a903e(&mut Self::length(array.op_arrow().op_arrow()));
        array = Self::EnsureSpace(isolate, array, length.wrapping_add(1), allocation_type::kYoung);
        let raw: Tagged_WeakArrayList = array.op_deref();
        // Reload length; GC might have removed elements from the array.
        length = *SafeHeapObjectSize::base_value_a903e(&mut Self::length(raw.op_arrow()));
        Self::Set_Tagged_MaybeObject(raw.op_arrow(), length, value.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_length(raw.op_arrow(), length.wrapping_add(1));
        array
    }

    pub unsafe fn AddToEnd_Tagged_Smi(
        isolate: *mut Isolate,
        mut array: Handle_WeakArrayList,
        value1: MaybeObjectDirectHandle,
        value2: Tagged_Smi,
    ) -> Handle_WeakArrayList {
        let mut length = *SafeHeapObjectSize::base_value_a903e(&mut Self::length(array.op_arrow().op_arrow()));
        array = Self::EnsureSpace(isolate, array, length.wrapping_add(2), allocation_type::kYoung);
        let raw: Tagged_WeakArrayList = array.op_deref();
        // Reload length; GC might have removed elements from the array.
        length = *SafeHeapObjectSize::base_value_a903e(&mut Self::length(array.op_arrow().op_arrow()));
        Self::Set_Tagged_MaybeObject(raw.op_arrow(), length, value1.op_deref(), UPDATE_WRITE_BARRIER);
        Self::Set(raw.op_arrow(), length.wrapping_add(1), value2);
        Self::set_length(raw.op_arrow(), length.wrapping_add(2));
        array
    }

    // static
    pub unsafe fn Append(
        isolate: *mut Isolate,
        mut array: DirectHandle_WeakArrayList,
        value: MaybeObjectDirectHandle,
        allocation: AllocationType,
    ) -> DirectHandle_WeakArrayList {
        let raw: Tagged_WeakArrayList = array.op_deref();
        let length: u32 = *SafeHeapObjectSize::base_value_a903e(&mut Self::length(raw.op_arrow()));
        if length < *SafeHeapObjectSize::base_value_a903e(&mut Self::capacity(raw.op_arrow())) {
            Self::Set_Tagged_MaybeObject(raw.op_arrow(), length, value.op_deref(), UPDATE_WRITE_BARRIER);
            Self::set_length(raw.op_arrow(), length.wrapping_add(1));
            return array;
        }
        // Not enough space in the array left, either grow, shrink or
        // compact the array.
        let new_length: u32 = Self::CountLiveElements(raw.op_arrow()).wrapping_add(1);
        let shrink: bool = new_length < length / 4;
        let grow: bool = 3u32.wrapping_mul(length / 4) < new_length;
        if shrink || grow {
            // Grow or shrink array and compact out-of-place.
            let new_capacity = Self::CapacityForLength(new_length);
            array = Factory::CompactWeakArrayList(Isolate::factory(isolate), array, new_capacity, allocation);
        } else {
            // Perform compaction in the current array.
            Self::Compact(array.op_arrow().op_arrow().op_arrow(), isolate);
        }
        let raw: Tagged_WeakArrayList = array.op_deref();
        // Reload length, allocation might have killed some weak refs.
        let index = *SafeHeapObjectSize::base_value_a903e(&mut Self::length(raw.op_arrow()));
        Self::Set_Tagged_MaybeObject(raw.op_arrow(), index, value.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_length(raw.op_arrow(), index.wrapping_add(1));
        array
    }

    pub unsafe fn Compact(this: *mut Self, isolate: *mut Isolate) {
        let length = *SafeHeapObjectSize::base_value_a903e(&mut Self::length(this));
        let mut new_length: u32 = 0;
        for i in 0..length {
            let value = Self::Get(this, i);
            if !value.base.IsCleared() {
                if new_length != i {
                    Self::Set_Tagged_MaybeObject(this, new_length, value, UPDATE_WRITE_BARRIER);
                }
                new_length = new_length.wrapping_add(1);
            }
        }
        Self::set_length(this, new_length);
    }

    pub unsafe fn IsFull(this: *const Self) -> bool {
        op_eq_SafeHeapObjectSize_ref(Self::length(this), Self::capacity(this))
    }

    // static
    pub unsafe fn EnsureSpace(
        isolate: *mut Isolate,
        mut array: Handle_WeakArrayList,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_WeakArrayList {
        let capacity = *SafeHeapObjectSize::base_value_a903e(&mut Self::capacity(array.op_arrow().op_arrow()));
        if capacity < length {
            let grow_by: u32 = Self::CapacityForLength(length).wrapping_sub(capacity);
            array = Factory::CopyWeakArrayListAndGrow(
                Isolate::factory(isolate),
                DirectHandle_WeakArrayList::new_WeakArrayList(array),
                grow_by,
                allocation,
            );
        }
        array
    }

    pub unsafe fn CountLiveWeakReferences(this: *const Self) -> u32 {
        let mut live_weak_references: u32 = 0;
        let len = *SafeHeapObjectSize::base_value_a903e(&mut Self::length(this));
        for i in 0..len {
            if Self::Get(this, i).base.IsWeak() {
                live_weak_references = live_weak_references.wrapping_add(1);
            }
        }
        live_weak_references
    }

    pub unsafe fn CountLiveElements(this: *const Self) -> u32 {
        let mut non_cleared_objects: u32 = 0;
        let len = *SafeHeapObjectSize::base_value_a903e(&mut Self::length(this));
        for i in 0..len {
            if !Self::Get(this, i).base.IsCleared() {
                non_cleared_objects = non_cleared_objects.wrapping_add(1);
            }
        }
        non_cleared_objects
    }

    pub unsafe fn RemoveOne(this: *mut Self, value: MaybeObjectDirectHandle) -> bool {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut Self::length(this));
        let last_index: i32 = (len as i32).wrapping_sub(1);
        // Optimize for the most recently added element to be removed again.
        let cleared_value = ClearedValue();
        let mut i = last_index;
        while i >= 0 {
            'next: {
                if Self::Get(this, i as u32).base.op_ne_0_usize(value.op_deref().base) {
                    break 'next;
                }
                // Move the last element into this slot (or no-op, if this is the last
                // slot).
                Self::Set_Tagged_MaybeObject(this, i as u32, Self::Get(this, last_index as u32), UPDATE_WRITE_BARRIER);
                Self::Set_Tagged_MaybeObject(
                    this,
                    last_index as u32,
                    Tagged_MaybeObject::new_ClearedWeakValue(cleared_value),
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
        let len = *SafeHeapObjectSize::base_value_a903e(&mut Self::length(this));
        for i in 0..len {
            if Self::Get(this, i).base.op_eq_0_usize(value.base) {
                return true;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_ArrayList_Object_HeapObject {
    pub base: HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_ebc1 {
    pub base: FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_FixedArray_Object {
    pub base: FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_bc34 {
    pub base: FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_a8fc {
    pub base: TrustedFixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_0a70 {
    pub base: TrustedFixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_RegExpMatchInfo_Smi {
    pub base: FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_442b {
    pub base: HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_bd90 {
    pub base: FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_bb52 {
    pub base: TrustedFixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_6b0d {
    pub base: TrustedFixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_WeakArrayList_c721 {
    pub base: HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_WeakFixedArray_MaybeObject {
    pub base: FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedArrayBase_56cf {
    pub base: FixedArrayBase,
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut ArrayList { this as *mut ArrayList }
}

impl TaggedArrayBase_ebc1 {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut ClosureFeedbackCellArray { this as *mut ClosureFeedbackCellArray }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut FixedArray { this as *mut FixedArray }
}

impl TaggedArrayBase_bc34 {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut ObjectBoilerplateDescription {
        this as *mut ObjectBoilerplateDescription
    }
}

impl TaggedArrayBase_a8fc {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut ProtectedFixedArray { this as *mut ProtectedFixedArray }
}

impl TaggedArrayBase_0a70 {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut ProtectedWeakFixedArray { this as *mut ProtectedWeakFixedArray }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut RegExpMatchInfo { this as *mut RegExpMatchInfo }
}

impl TaggedArrayBase_442b {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut ScriptContextTable { this as *mut ScriptContextTable }
}

impl TaggedArrayBase_bb52 {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut TrustedFixedArray { this as *mut TrustedFixedArray }
}

impl TaggedArrayBase_6b0d {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut TrustedWeakFixedArray { this as *mut TrustedWeakFixedArray }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut WeakArrayList { this as *mut WeakArrayList }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut WeakFixedArray { this as *mut WeakFixedArray }
}

impl TaggedArrayBase_56cf {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut WeakHomomorphicFixedArray { this as *mut WeakHomomorphicFixedArray }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const ArrayList { this as *const ArrayList }
}

impl TaggedArrayBase_ebc1 {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const ClosureFeedbackCellArray {
        this as *const ClosureFeedbackCellArray
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const FixedArray { this as *const FixedArray }
}

impl TaggedArrayBase_bc34 {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const ObjectBoilerplateDescription {
        this as *const ObjectBoilerplateDescription
    }
}

impl TaggedArrayBase_a8fc {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const ProtectedFixedArray { this as *const ProtectedFixedArray }
}

impl TaggedArrayBase_0a70 {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const ProtectedWeakFixedArray {
        this as *const ProtectedWeakFixedArray
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const RegExpMatchInfo { this as *const RegExpMatchInfo }
}

impl TaggedArrayBase_442b {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const ScriptContextTable { this as *const ScriptContextTable }
}

impl TaggedArrayBase_bd90 {
    #[inline(always)]
    pub unsafe fn derived(this: *const Self) -> *const SloppyArgumentsElements {
        this as *const SloppyArgumentsElements
    }
}

impl TaggedArrayBase_bb52 {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const TrustedFixedArray { this as *const TrustedFixedArray }
}

impl TaggedArrayBase_6b0d {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const TrustedWeakFixedArray {
        this as *const TrustedWeakFixedArray
    }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const WeakArrayList { this as *const WeakArrayList }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const WeakFixedArray { this as *const WeakFixedArray }
}

impl TaggedArrayBase_56cf {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const WeakHomomorphicFixedArray {
        this as *const WeakHomomorphicFixedArray
    }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).capacity_ }
}

impl TaggedArrayBase_ebc1 {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).base.base.length_ }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).base.base.length_ }
}

impl TaggedArrayBase_bc34 {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).base.base.length_ }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).base.base.length_ }
}

impl TaggedArrayBase_0a70 {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).base.base.length_ }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).base.base.length_ }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).capacity_ }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).base.base.length_ }
}

impl TaggedArrayBase_6b0d {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).base.base.length_ }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).capacity_ }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).base.base.length_ }
}

impl TaggedArrayBase_56cf {
    #[inline]
    pub unsafe fn capacity_field(this: *mut Self) -> *mut u32 { &raw mut (*Self::derived(this)).base.base.length_ }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).capacity_
    }
}

impl TaggedArrayBase_ebc1 {
    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }
}

impl TaggedArrayBase_bc34 {
    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }
}

impl TaggedArrayBase_0a70 {
    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).capacity_
    }
}

impl TaggedArrayBase_bd90 {
    #[inline]
    pub unsafe fn capacity_field(this: *const Self) -> *const u32 {
        &raw const (*Self::derived(this)).base.base.length_
    }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }
}

impl TaggedArrayBase_6b0d {
    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }
}

impl TaggedArrayBase_56cf {
    #[inline]
    pub unsafe fn capacity_field_const(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
}

impl TaggedArrayBase_ebc1 {
    pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
}

impl TaggedArrayBase_FixedArray_Object {
    pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
}

impl TaggedArrayBase_bc34 {
    pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
}

impl TaggedArrayBase_a8fc {
    pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
}

impl TaggedArrayBase_0a70 {
    pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    pub const kDefaultMode: WriteBarrierMode = SKIP_WRITE_BARRIER;
}

impl TaggedArrayBase_442b {
    pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
}

impl TaggedArrayBase_bb52 {
    pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
}

impl TaggedArrayBase_6b0d {
    pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
}

impl TaggedArrayBase_WeakArrayList_c721 {
    pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
}

impl TaggedArrayBase_56cf {
    pub const kDefaultMode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_ebc1 {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_FixedArray_Object {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_bc34 {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_a8fc {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_0a70 {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_442b {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_bd90 {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_bb52 {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_6b0d {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_WeakArrayList_c721 {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_56cf {
    pub const kElementSize: i32 = kTaggedSize;
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_40648(*Self::capacity_field_const(this))
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_40648(*Self::capacity_field_const(this))
    }
}

impl TaggedArrayBase_bc34 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_40648(*Self::capacity_field_const(this))
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_40648(*Self::capacity_field_const(this))
    }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_40648(*Self::capacity_field_const(this))
    }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn capacity_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field_const(this)))
    }
}

impl TaggedArrayBase_ebc1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field_const(this)))
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn capacity_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field_const(this)))
    }
}

impl TaggedArrayBase_bc34 {
    #[inline]
    pub unsafe fn capacity_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field_const(this)))
    }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn capacity(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field_const(this)))
    }
}

impl TaggedArrayBase_0a70 {
    #[inline]
    pub unsafe fn capacity(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field_const(this)))
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn capacity_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field_const(this)))
    }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn capacity_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field_const(this)))
    }
}

impl TaggedArrayBase_bd90 {
    #[inline]
    pub unsafe fn capacity(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field(this)))
    }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn capacity(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field_const(this)))
    }
}

impl TaggedArrayBase_6b0d {
    #[inline]
    pub unsafe fn capacity(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field_const(this)))
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn capacity(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field_const(this)))
    }
}

impl TaggedArrayBase_56cf {
    #[inline]
    pub unsafe fn capacity(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d(AsAtomic32::Acquire_Load_const_u32(Self::capacity_field_const(this)))
    }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_ebc1 {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_bc34 {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_0a70 {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_6b0d {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_56cf {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32) { *Self::capacity_field(this) = value; }
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn set_capacity_ReleaseStoreTag(this: *mut Self, value: u32, p2: ReleaseStoreTag) {
        AsAtomic32::Release_Store_u32(Self::capacity_field(this), value);
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn set_capacity_ReleaseStoreTag(this: *mut Self, value: u32, p2: ReleaseStoreTag) {
        AsAtomic32::Release_Store_u32(Self::capacity_field(this), value);
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn set_capacity_ReleaseStoreTag(this: *mut Self, value: u32, p2: ReleaseStoreTag) {
        AsAtomic32::Release_Store_u32(Self::capacity_field(this), value);
    }
}

impl TaggedArrayBase_FixedArray_Object {
    // Maximal allowed capacity, in number of elements. Chosen s.t. the byte size
    // fits into a Smi which is necessary for being able to create a free space
    // filler.
    pub const kMaxCapacity: u32 = kMaxFixedArrayCapacity;
}

impl TaggedArrayBase_bc34 {
    pub const kMaxCapacity: u32 = kMaxFixedArrayCapacity;
}

impl TaggedArrayBase_a8fc {
    pub const kMaxCapacity: u32 = kMaxFixedArrayCapacity;
}

impl TaggedArrayBase_bb52 {
    pub const kMaxCapacity: u32 = kMaxFixedArrayCapacity;
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    pub const kMaxCapacity: u32 = kMaxFixedArrayCapacity;
}

impl TaggedArrayBase_56cf {
    pub const kMaxCapacity: u32 = kMaxFixedArrayCapacity;
}

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        ArrayList::OffsetOfDataStart_ArrayList().wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_ebc1 {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        ClosureFeedbackCellArray::OffsetOfDataStart_ClosureFeedbackCellArray()
            .wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        FixedArray::OffsetOfDataStart_FixedArray().wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_bc34 {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        ObjectBoilerplateDescription::OffsetOfDataStart_ObjectBoilerplateDescription()
            .wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        ProtectedFixedArray::OffsetOfDataStart_ProtectedFixedArray()
            .wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_0a70 {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        ProtectedWeakFixedArray::OffsetOfDataStart_ProtectedWeakFixedArray()
            .wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        RegExpMatchInfo::OffsetOfDataStart_RegExpMatchInfo().wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_442b {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        ScriptContextTable::OffsetOfDataStart_ScriptContextTable()
            .wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_bd90 {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        SloppyArgumentsElements::OffsetOfDataStart_SloppyArgumentsElements()
            .wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        TrustedFixedArray::OffsetOfDataStart_TrustedFixedArray().wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_6b0d {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        TrustedWeakFixedArray::OffsetOfDataStart_TrustedWeakFixedArray()
            .wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_WeakArrayList_c721 {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        WeakArrayList::OffsetOfDataStart_WeakArrayList().wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        WeakFixedArray::OffsetOfDataStart_WeakFixedArray().wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_56cf {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        WeakHomomorphicFixedArray::OffsetOfDataStart_WeakHomomorphicFixedArray()
            .wrapping_add(capacity.wrapping_mul(Self::kElementSize))
    }
}

impl TaggedArrayBase_FixedArray_Object {
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 { Self::SizeFor(index) }
}

impl TaggedArrayBase_a8fc {
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 { Self::SizeFor(index) }
}

impl TaggedArrayBase_bd90 {
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 { Self::SizeFor(index) }
}

impl TaggedArrayBase_bb52 {
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 { Self::SizeFor(index) }
}

impl TaggedArrayBase_WeakFixedArray_MaybeObject {
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 { Self::SizeFor(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray {
    pub base: TaggedArrayBase_FixedArray_Object,
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

impl FixedArray {
    pub const kMapRootIndex: RootIndex = root_index::kFixedArrayMap;

    pub const kMaxLength: u32 = TaggedArrayBase_FixedArray_Object::kMaxCapacity;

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

    pub const kMaxLength: u32 = TaggedArrayBase_bb52::kMaxCapacity;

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

    pub const kMaxLength: u32 = TaggedArrayBase_a8fc::kMaxCapacity;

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

    // Maximal allowed length, in number of elements. Chosen s.t. the byte size
    // fits into a Smi which is necessary for being able to create a free space
    // filler.
    // TODO(jgruber): The kMaxLength could be larger (`(Smi::kMaxValue -
    // sizeof(Header)) / kElementSize`), but our tests rely on a
    // smaller maximum to avoid timeouts.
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
    pub unsafe fn SizeForCapacity(capacity: u32) -> i32 { TaggedArrayBase_WeakArrayList_c721::SizeFor(capacity as i32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayList_Iterator_ {
    pub index_: u32,
    pub array_: Tagged_WeakArrayList,
}

impl WeakArrayList_Iterator_ {
    #[inline]
    pub unsafe fn new(array: Tagged_WeakArrayList) -> Self { Self { index_: 0, array_: array } }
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
