// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/trusted-object-inl.h, src/objects/trusted-object.h

use crate::lib::__atomic::atomic::{__atomic_base_u32_0, atomic_u32};
use crate::lib::__atomic::memory_order::memory_order_;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::include::v8_internal::TrustedPointerTagRange;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::compressed_slots::{ProtectedMaybeObjectSlot, ProtectedPointerSlot};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_7ba8, Tagged_HeapObject, Tagged_Object, Tagged_ProtectedFixedArray, Tagged_ProtectedWeakFixedArray,
    Tagged_ReadOnly_Map, Tagged_TrustedByteArray, Tagged_TrustedFixedAddressArray, Tagged_TrustedFixedArray,
    Tagged_TrustedManaged_NativeModule, Tagged_TrustedObject, Tagged_TrustedPodArray_WireBytesRef,
    Tagged_WasmDispatchTable, Tagged_WasmDispatchTableForImports,
};
use crate::src::objects::tagged_field::{
    TaggedField_0792, TaggedField_192d, TaggedField_5a8d, TaggedField_5da4, TaggedField_7444, TaggedField_8fb2,
    TaggedField_Object_0_418d, TaggedField_TrustedByteArray_6027, TaggedField_TrustedObject_0_4572, TaggedField_be00,
    TaggedField_cdcb, TaggedField_d7c5,
};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::{InitSelfTrustedPointerField, TrustedPointerField};
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::sandbox::trusted_pointer_tag::{TrustedPointerTagFromInstanceType, kUnpublishedTrustedPointerTag};
use std::mem::offset_of;

impl TrustedObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, map: Tagged_ReadOnly_Map) { HeapObject::ctor(this as *mut HeapObject, map); }

    #[inline]
    pub unsafe fn ReadProtectedPointerField_ProtectedFixedArray(
        this: *const Self,
        offset: i32,
    ) -> Tagged_ProtectedFixedArray {
        TaggedField_d7c5::load(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject), offset)
    }

    #[inline]
    pub unsafe fn ReadProtectedPointerField_ProtectedWeakFixedArray(
        this: *const Self,
        offset: i32,
    ) -> Tagged_ProtectedWeakFixedArray {
        TaggedField_0792::load(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject), offset)
    }

    #[inline]
    pub unsafe fn ReadProtectedPointerField_TrustedByteArray(
        this: *const Self,
        offset: i32,
    ) -> Tagged_TrustedByteArray {
        TaggedField_TrustedByteArray_6027::load(
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            offset,
        )
    }

    #[inline]
    pub unsafe fn ReadProtectedPointerField_TrustedFixedAddressArray(
        this: *const Self,
        offset: i32,
    ) -> Tagged_TrustedFixedAddressArray {
        TaggedField_5da4::load(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject), offset)
    }

    #[inline]
    pub unsafe fn ReadProtectedPointerField_TrustedFixedArray(
        this: *const Self,
        offset: i32,
    ) -> Tagged_TrustedFixedArray {
        TaggedField_cdcb::load(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject), offset)
    }

    #[inline]
    pub unsafe fn ReadProtectedPointerField_c1f7(this: *const Self, offset: i32) -> Tagged_7ba8 {
        TaggedField_be00::load(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject), offset)
    }

    #[inline]
    pub unsafe fn ReadProtectedPointerField_TrustedManaged_NativeModule(
        this: *const Self,
        offset: i32,
    ) -> Tagged_TrustedManaged_NativeModule {
        TaggedField_7444::load(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject), offset)
    }

    #[inline]
    pub unsafe fn ReadProtectedPointerField_TrustedObject(this: *const Self, offset: i32) -> Tagged_TrustedObject {
        TaggedField_TrustedObject_0_4572::load(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject), offset)
    }

    #[inline]
    pub unsafe fn ReadProtectedPointerField_TrustedPodArray_WireBytesRef(
        this: *const Self,
        offset: i32,
    ) -> Tagged_TrustedPodArray_WireBytesRef {
        TaggedField_192d::load(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject), offset)
    }

    #[inline]
    pub unsafe fn ReadProtectedPointerField_WasmDispatchTable(
        this: *const Self,
        offset: i32,
    ) -> Tagged_WasmDispatchTable {
        TaggedField_5a8d::load(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject), offset)
    }

    #[inline]
    pub unsafe fn ReadProtectedPointerField_WasmDispatchTableForImports(
        this: *const Self,
        offset: i32,
    ) -> Tagged_WasmDispatchTableForImports {
        TaggedField_8fb2::load(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject), offset)
    }

    #[inline]
    pub unsafe fn WriteProtectedPointerField(this: *mut Self, offset: i32, value: Tagged_TrustedObject) {
        TaggedField_TrustedObject_0_4572::store(
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            offset,
            value,
        );
    }

    #[inline]
    pub unsafe fn IsProtectedPointerFieldEmpty(this: *const Self, offset: i32) -> bool {
        TaggedField_Object_0_418d::load(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject), offset)
            .base
            .op_eq_1_usize(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn ClearProtectedPointerField(this: *mut Self, offset: i32) {
        TaggedField_Object_0_418d::store(
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            offset,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        );
    }

    #[inline]
    pub unsafe fn RawProtectedPointerField(this: *const Self, byte_offset: i32) -> ProtectedPointerSlot {
        ProtectedPointerSlot::new(HeapObject::field_address(this as *const HeapObject, byte_offset as usize))
    }

    #[inline]
    pub unsafe fn RawProtectedMaybeObjectField(this: *const Self, byte_offset: i32) -> ProtectedMaybeObjectSlot {
        ProtectedMaybeObjectSlot::new_usize(HeapObject::field_address(this as *const HeapObject, byte_offset as usize))
    }
}

impl ExposedTrustedObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, map: Tagged_ReadOnly_Map) {
        TrustedObject::ctor(this as *mut TrustedObject, map);
        (*this).self_trusted_pointer_ = atomic_u32::new();
    }

    #[inline]
    pub unsafe fn InitAndPublish(this: *mut Self, isolate: *mut Isolate) {
        Self::InitSelfTrustedPointerField(
            this,
            &raw mut (*this).self_trusted_pointer_,
            IsolateForSandbox::new_Isolate(isolate),
            Isolate::trusted_pointer_publishing_scope(isolate),
        );
    }

    #[inline]
    pub unsafe fn InitAndPublish_LocalIsolate_ptr(this: *mut Self, isolate: *mut LocalIsolate) {
        // Background threads using LocalIsolates don't use
        // TrustedPointerPublishingScopes.
        Self::InitSelfTrustedPointerField(
            this,
            &raw mut (*this).self_trusted_pointer_,
            IsolateForSandbox::new_LocalIsolate(isolate),
            std::ptr::null_mut::<TrustedPointerPublishingScope>(),
        );
    }

    #[inline]
    pub unsafe fn InitDontPublish(this: *mut Self, isolate: *mut Isolate) {
        InitSelfTrustedPointerField(
            &raw mut (*this).self_trusted_pointer_ as usize,
            IsolateForSandbox::new_Isolate(isolate),
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            kUnpublishedTrustedPointerTag,
            Isolate::trusted_pointer_publishing_scope(isolate),
        );
    }

    #[inline]
    pub unsafe fn InitDontPublish_LocalIsolate_ptr(this: *mut Self, isolate: *mut LocalIsolate) {
        InitSelfTrustedPointerField(
            &raw mut (*this).self_trusted_pointer_ as usize,
            IsolateForSandbox::new_LocalIsolate(isolate),
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            kUnpublishedTrustedPointerTag,
            std::ptr::null_mut::<TrustedPointerPublishingScope>(),
        );
    }

    #[inline]
    pub unsafe fn Publish(this: *mut Self, isolate: *mut Isolate) {
        Self::Publish_IsolateForSandbox(this, IsolateForSandbox::new_Isolate(isolate));
    }

    #[inline]
    pub unsafe fn Publish_IsolateForSandbox(this: *mut Self, mut isolate: IsolateForSandbox) {
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*this).base.base).op_arrow());
        let tag = TrustedPointerTagFromInstanceType(instance_type, SharedFlag::base_new_bool_ref_758fd(false));
        let handle =
            __atomic_base_u32_0::load(&raw const (*this).self_trusted_pointer_.base.base, memory_order_::acquire);
        let table: *mut TrustedPointerTable =
            IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TrustedPointerTagRange::new(tag));
        TrustedPointerTable::Publish(table, handle, tag);
    }

    #[inline]
    pub unsafe fn Unpublish(this: *mut Self, mut isolate: IsolateForSandbox) {
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*this).base.base).op_arrow());
        let tag = TrustedPointerTagFromInstanceType(instance_type, SharedFlag::base_new_bool_ref_758fd(false));
        let handle =
            __atomic_base_u32_0::load(&raw const (*this).self_trusted_pointer_.base.base, memory_order_::acquire);
        let table: *mut TrustedPointerTable =
            IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TrustedPointerTagRange::new(tag));
        TrustedPointerTable::Unpublish(table, handle);
    }

    #[inline]
    pub unsafe fn IsPublished(this: *const Self, isolate: IsolateForSandbox) -> bool {
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*this).base.base).op_arrow());
        let tag = TrustedPointerTagFromInstanceType(instance_type, SharedFlag::base_new_bool_ref_758fd(false));
        !TrustedPointerField::IsTrustedPointerFieldUnpublished_IsolateForSandbox(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            offset_of!(Self, self_trusted_pointer_),
            TrustedPointerTagRange::new(tag),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn self_trusted_pointer_handle(this: *const Self) -> u32 {
        __atomic_base_u32_0::load(&raw const (*this).self_trusted_pointer_.base.base, memory_order_::relaxed)
    }

    #[inline]
    pub unsafe fn InitSelfTrustedPointerField(
        this: *mut Self,
        field_ptr: *mut atomic_u32,
        isolate: IsolateForSandbox,
        opt_publishing_scope: *mut TrustedPointerPublishingScope,
    ) {
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*this).base.base).op_arrow());
        let shared = SharedFlag::base_new_bool_ref_758fd(HeapLayout::InAnySharedSpace(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
        ));
        let tag = TrustedPointerTagFromInstanceType(instance_type, shared);
        InitSelfTrustedPointerField(
            field_ptr as usize,
            isolate,
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            tag,
            opt_publishing_scope,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedObject {
    pub base: HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExposedTrustedObject {
    pub base: TrustedObject,
    // The 'self' indirect pointer is only available when the sandbox is enabled.
    // Otherwise, these objects are referenced through direct pointers.
    pub self_trusted_pointer_: atomic_u32,
}
