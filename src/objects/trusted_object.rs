// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/trusted-object-inl.h, src/objects/trusted-object.h

use crate::include::v8_internal::TagRange;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_ForceState_0};
use crate::lib::__atomic::memory_order::memory_order_;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::ptr_compr::{TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::compressed_slots::{OffHeapCompressedObjectSlot, ProtectedMaybeObjectSlot};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_ReadOnly_Map, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{TaggedField, TaggedField_Object_0_418d, TaggedField_TrustedObject_0_4572};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::{InitSelfTrustedPointerField, TrustedPointerField};
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::sandbox::trusted_pointer_tag::{TrustedPointerTagFromInstanceType, kUnpublishedTrustedPointerTag};
use rt::offset_of;

impl TrustedObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(this: *mut Self, map: Tagged_ReadOnly_Map) { HeapObject::ctor(this as *mut HeapObject, map); }

    /// Protected pointers.
    ///
    /// These are pointers for which it is guaranteed that neither the pointer-to
    /// object nor the pointer itself can be modified by an attacker. In practice,
    /// this means that they must be pointers between objects in trusted space,
    /// outside of the sandbox, where they are protected from an attacker. As
    /// such, the slot accessors for these slots only exist on TrustedObjects but
    /// not on other HeapObjects.
    #[inline]
    pub unsafe fn ReadProtectedPointerField<T: Copy>(
        this: *const Self,
        offset: i32,
    ) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        TaggedField::<T, 0, V8HeapCompressionSchemeImpl<TrustedCage>>::internal_load_Tagged_HeapObject_i32_68b69(
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            offset,
        )
    }

    #[inline]
    pub unsafe fn WriteProtectedPointerField(
        this: *mut Self,
        offset: i32,
        value: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
    ) {
        TaggedField_TrustedObject_0_4572::store_Tagged_HeapObject_i32_Tagged_TrustedObject(
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            offset,
            value,
        );
    }

    #[inline]
    pub unsafe fn IsProtectedPointerFieldEmpty(this: *const Self, offset: i32) -> bool {
        TaggedField_Object_0_418d::internal_load_Tagged_HeapObject_i32_95f27(
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            offset,
        )
        .base
        .op_eq::<1>(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn ClearProtectedPointerField(this: *mut Self, offset: i32) {
        TaggedField_Object_0_418d::store_Tagged_HeapObject_i32_Tagged_Object(
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            offset,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        );
    }

    #[inline]
    pub unsafe fn RawProtectedPointerField(
        this: *const Self,
        byte_offset: i32,
    ) -> OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>> {
        OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<TrustedCage>>::new(HeapObject::field_address(
            this as *const HeapObject,
            byte_offset as usize,
        ))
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
        (*this).self_trusted_pointer_ = __Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>>::__Cr_new_4bc4e();
    }

    /// Initializes this object by allocating its pointer table entry. This
    /// initializer function immediately makes the trusted object accessible from
    /// within the sandbox ("publishes" it). If that is undesirable (e.g. because
    /// the object may be in an inconsistent state or require addition
    /// validation), use the InitDontPublish variant instead.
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

    /// Initializes this object by allocating its pointer table entry, but doesn't
    /// yet make the object accessible from within the sandbox. This is achieved
    /// by using a special "unpublished" tag for the table entry, which causes any
    /// access to the object via the table (so from within the sandbox) to fail
    /// the type check. The object will need to be published manually before it
    /// can be used by calling the Publish method.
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

    /// Publishes this object so it becomes accessible from within the sandbox.
    ///
    /// This is only needed if the object was initialized without publishing it,
    /// in which case its pointer table entry will not be usable (as it uses an
    /// invalid type tag) until this method is called.
    #[inline]
    pub unsafe fn Publish(this: *mut Self, isolate: *mut Isolate) {
        Self::Publish_IsolateForSandbox(this, IsolateForSandbox::new_Isolate(isolate));
    }

    #[inline]
    pub unsafe fn Publish_IsolateForSandbox(this: *mut Self, mut isolate: IsolateForSandbox) {
        // Currently only non-shared objects can be unpublished. We could change that
        // in the future, which would probably require a new shared+unpublished tag.
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*this).base.base).op_arrow());
        let tag = TrustedPointerTagFromInstanceType(
            instance_type,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        let handle = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).self_trusted_pointer_.base.base,
            memory_order_::acquire,
        );
        let table = IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TagRange::new(tag));
        TrustedPointerTable::Publish(table, handle, tag);
    }

    /// Undoes earlier publishing of this object, making it inaccessible from
    /// within the sandbox.
    /// This is recommended when a trusted object is no longer used, e.g. the old
    /// backing store of a growable table.
    #[inline]
    pub unsafe fn Unpublish(this: *mut Self, mut isolate: IsolateForSandbox) {
        // Currently only non-shared objects can be unpublished. We could change that
        // in the future, which would probably require a new shared+unpublished tag.
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*this).base.base).op_arrow());
        let tag = TrustedPointerTagFromInstanceType(
            instance_type,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        let handle = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).self_trusted_pointer_.base.base,
            memory_order_::acquire,
        );
        let table = IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TagRange::new(tag));
        TrustedPointerTable::Unpublish(table, handle);
    }

    /// Returns true if this trusted object is "published", i.e. accessible from
    /// within the sandbox via the trusted pointer table.
    #[inline]
    pub unsafe fn IsPublished(this: *const Self, isolate: IsolateForSandbox) -> bool {
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*this).base.base).op_arrow());
        let tag = TrustedPointerTagFromInstanceType(
            instance_type,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        !TrustedPointerField::IsTrustedPointerFieldUnpublished_IsolateForSandbox(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            offset_of!(Self, self_trusted_pointer_),
            TagRange::new(tag),
            isolate,
        )
    }

    /// Returns the 'self' indirect pointer of this object.
    /// This indirect pointer references a pointer table entry (either in the
    /// trusted pointer table or the code pointer table for Code objects) through
    /// which this object can be referenced from inside the sandbox.
    #[inline]
    pub unsafe fn self_trusted_pointer_handle(this: *const Self) -> u32 {
        __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).self_trusted_pointer_.base.base,
            memory_order_::relaxed,
        )
    }

    #[inline]
    pub unsafe fn InitSelfTrustedPointerField(
        this: *mut Self,
        field_ptr: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
        isolate: IsolateForSandbox,
        opt_publishing_scope: *mut TrustedPointerPublishingScope,
    ) {
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*this).base.base).op_arrow());
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(HeapLayout::InAnySharedSpace(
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
    /// The 'self' indirect pointer is only available when the sandbox is enabled.
    /// Otherwise, these objects are referenced through direct pointers.
    pub self_trusted_pointer_: __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
}
