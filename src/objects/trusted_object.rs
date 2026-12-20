// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/trusted-object-inl.h, src/objects/trusted-object.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::atomic::{AtomicBaseTrue, __atomic_base, __cxx_atomic_base_impl, atomic, memory_order_};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::ptr_compr::TrustedSpaceCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::factory_base::{InitAndPublish, InitDontPublish};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::compressed_slots::{ProtectedMaybeObjectSlot, ProtectedPointerSlot};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::{TrustedPointerField, init_self_trusted_pointer_field};
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::sandbox::trusted_pointer_tag::{UNPUBLISHED_TRUSTED_POINTER_TAG, trusted_pointer_tag_from_instance_type};
use rt::offset_of;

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
    pub self_trusted_pointer: atomic<u32, AtomicBaseTrue<u32>>,
}

impl TrustedObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(this: *mut Self, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>) {
        HeapObject::construct(this as *mut HeapObject, map);
    }

    /// Protected pointers.
    ///
    /// These are pointers for which it is guaranteed that neither the pointer-to
    /// object nor the pointer itself can be modified by an attacker. In practice,
    /// this means that they must be pointers between objects in trusted space,
    /// outside of the sandbox, where they are protected from an attacker. As
    /// such, the slot accessors for these slots only exist on TrustedObjects but
    /// not on other HeapObjects.
    #[inline]
    pub unsafe fn read_protected_pointer_field<T: Copy>(this: *const Self, offset: i32) -> Tagged<T> {
        TaggedField::<T, 0, TrustedSpaceCompressionScheme>::load_2::<Tagged<T>>(
            TaggedHeapObject::from_heap_object(this as *const HeapObject),
            offset,
        )
    }

    #[inline]
    pub unsafe fn write_protected_pointer_field(this: *mut Self, offset: i32, value: Tagged<Self>) {
        TaggedField::<Self, 0, TrustedSpaceCompressionScheme>::store_i32::<Tagged<Self>>(
            TaggedHeapObject::from_heap_object(this as *const HeapObject),
            offset,
            value,
        );
    }

    #[inline]
    pub unsafe fn is_protected_pointer_field_empty(this: *const Self, offset: i32) -> bool {
        TaggedField::<Object, 0, TrustedSpaceCompressionScheme>::load_2::<TaggedObject>(
            TaggedHeapObject::from_heap_object(this as *const HeapObject),
            offset,
        )
        .base
        .eq(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn clear_protected_pointer_field(this: *mut Self, offset: i32) {
        TaggedField::<Object, 0, TrustedSpaceCompressionScheme>::store_i32::<TaggedObject>(
            TaggedHeapObject::from_heap_object(this as *const HeapObject),
            offset,
            TaggedObject::from_tagged_impl(Smi::zero().base),
        );
    }

    #[inline]
    pub unsafe fn raw_protected_pointer_field(this: *const Self, byte_offset: i32) -> ProtectedPointerSlot {
        ProtectedPointerSlot::new(HeapObject::field_address(this as *const HeapObject, byte_offset as usize))
    }

    #[inline]
    pub unsafe fn raw_protected_maybe_object_field(this: *const Self, byte_offset: i32) -> ProtectedMaybeObjectSlot {
        ProtectedMaybeObjectSlot::with_ptr(HeapObject::field_address(this as *const HeapObject, byte_offset as usize))
    }
}

impl ExposedTrustedObject {
    #[inline]
    pub unsafe fn construct(this: *mut Self, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>) {
        TrustedObject::construct(this as *mut TrustedObject, map);
        (*this).self_trusted_pointer = atomic::<u32, AtomicBaseTrue<u32>>::new();
    }

    /// Initializes this object by allocating its pointer table entry. This
    /// initializer function immediately makes the trusted object accessible from
    /// within the sandbox ("publishes" it). If that is undesirable (e.g. because
    /// the object may be in an inconsistent state or require addition
    /// validation), use the InitDontPublish variant instead.
    #[inline]
    pub unsafe fn init_and_publish(this: *mut Self, isolate: *mut Isolate) {
        Self::init_self_trusted_pointer_field(
            this,
            &raw mut (*this).self_trusted_pointer,
            IsolateForSandbox::new::<Isolate>(isolate),
            Isolate::trusted_pointer_publishing_scope(isolate),
        );
    }
}

rt::forward!(ExposedTrustedObject as InitAndPublish<Isolate>: init_and_publish(this: *mut Self, isolate: *mut Isolate) = Self::init_and_publish);

impl ExposedTrustedObject {
    #[inline]
    pub unsafe fn init_and_publish_local_isolate(this: *mut Self, isolate: *mut LocalIsolate) {
        // Background threads using LocalIsolates don't use
        // TrustedPointerPublishingScopes.
        Self::init_self_trusted_pointer_field(
            this,
            &raw mut (*this).self_trusted_pointer,
            IsolateForSandbox::new::<LocalIsolate>(isolate),
            std::ptr::null_mut::<TrustedPointerPublishingScope>(),
        );
    }
}

rt::forward!(ExposedTrustedObject as InitAndPublish<LocalIsolate>: init_and_publish(this: *mut Self, isolate: *mut LocalIsolate) = Self::init_and_publish_local_isolate);

impl ExposedTrustedObject {
    /// Initializes this object by allocating its pointer table entry, but doesn't
    /// yet make the object accessible from within the sandbox. This is achieved
    /// by using a special "unpublished" tag for the table entry, which causes any
    /// access to the object via the table (so from within the sandbox) to fail
    /// the type check. The object will need to be published manually before it
    /// can be used by calling the Publish method.
    #[inline]
    pub unsafe fn init_dont_publish(this: *mut Self, isolate: *mut Isolate) {
        init_self_trusted_pointer_field(
            &raw mut (*this).self_trusted_pointer as usize,
            IsolateForSandbox::new::<Isolate>(isolate),
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
            UNPUBLISHED_TRUSTED_POINTER_TAG,
            Isolate::trusted_pointer_publishing_scope(isolate),
        );
    }
}

rt::forward!(ExposedTrustedObject as InitDontPublish<Isolate>: init_dont_publish(this: *mut Self, isolate: *mut Isolate) = Self::init_dont_publish);

impl ExposedTrustedObject {
    #[inline]
    pub unsafe fn init_dont_publish_local_isolate(this: *mut Self, isolate: *mut LocalIsolate) {
        init_self_trusted_pointer_field(
            &raw mut (*this).self_trusted_pointer as usize,
            IsolateForSandbox::new::<LocalIsolate>(isolate),
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
            UNPUBLISHED_TRUSTED_POINTER_TAG,
            std::ptr::null_mut::<TrustedPointerPublishingScope>(),
        );
    }
}

rt::forward!(ExposedTrustedObject as InitDontPublish<LocalIsolate>: init_dont_publish(this: *mut Self, isolate: *mut LocalIsolate) = Self::init_dont_publish_local_isolate);

impl ExposedTrustedObject {
    /// Publishes this object so it becomes accessible from within the sandbox.
    ///
    /// This is only needed if the object was initialized without publishing it,
    /// in which case its pointer table entry will not be usable (as it uses an
    /// invalid type tag) until this method is called.
    #[inline]
    pub unsafe fn publish(this: *mut Self, isolate: *mut Isolate) {
        Self::publish_isolate_for_sandbox(this, IsolateForSandbox::new::<Isolate>(isolate));
    }

    #[inline]
    pub unsafe fn publish_isolate_for_sandbox(this: *mut Self, mut isolate: IsolateForSandbox) {
        // Currently only non-shared objects can be unpublished. We could change that
        // in the future, which would probably require a new shared+unpublished tag.
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*this).base.base).arrow());
        let tag = trusted_pointer_tag_from_instance_type(instance_type, SharedFlag::new(false));
        let handle = __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*this).self_trusted_pointer.base.base,
            memory_order_::ACQUIRE,
        );
        let table =
            IsolateForSandbox::get_trusted_pointer_table_for(&raw mut isolate, CppHeapPointerTagRange::new(tag));
        TrustedPointerTable::publish(table, handle, tag);
    }

    /// Undoes earlier publishing of this object, making it inaccessible from
    /// within the sandbox.
    /// This is recommended when a trusted object is no longer used, e.g. the old
    /// backing store of a growable table.
    #[inline]
    pub unsafe fn unpublish(this: *mut Self, mut isolate: IsolateForSandbox) {
        // Currently only non-shared objects can be unpublished. We could change that
        // in the future, which would probably require a new shared+unpublished tag.
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*this).base.base).arrow());
        let tag = trusted_pointer_tag_from_instance_type(instance_type, SharedFlag::new(false));
        let handle = __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*this).self_trusted_pointer.base.base,
            memory_order_::ACQUIRE,
        );
        let table =
            IsolateForSandbox::get_trusted_pointer_table_for(&raw mut isolate, CppHeapPointerTagRange::new(tag));
        TrustedPointerTable::unpublish(table, handle);
    }

    /// Returns true if this trusted object is "published", i.e. accessible from
    /// within the sandbox via the trusted pointer table.
    #[inline]
    pub unsafe fn is_published(this: *const Self, isolate: IsolateForSandbox) -> bool {
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*this).base.base).arrow());
        let tag = trusted_pointer_tag_from_instance_type(instance_type, SharedFlag::new(false));
        !TrustedPointerField::is_trusted_pointer_field_unpublished(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
            offset_of!(Self, self_trusted_pointer),
            CppHeapPointerTagRange::new(tag),
            isolate,
        )
    }

    /// Returns the 'self' indirect pointer of this object.
    /// This indirect pointer references a pointer table entry (either in the
    /// trusted pointer table or the code pointer table for Code objects) through
    /// which this object can be referenced from inside the sandbox.
    #[inline]
    pub unsafe fn self_trusted_pointer_handle(this: *const Self) -> u32 {
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*this).self_trusted_pointer.base.base,
            memory_order_::RELAXED,
        )
    }

    #[inline]
    pub unsafe fn init_self_trusted_pointer_field(
        this: *mut Self,
        field_ptr: *mut atomic<u32, AtomicBaseTrue<u32>>,
        isolate: IsolateForSandbox,
        opt_publishing_scope: *mut TrustedPointerPublishingScope,
    ) {
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*this).base.base).arrow());
        let shared = SharedFlag::new(HeapLayout::in_any_shared_space(TaggedHeapObject::from_heap_object(
            &raw const (*this).base.base,
        )));
        let tag = trusted_pointer_tag_from_instance_type(instance_type, shared);
        init_self_trusted_pointer_field(
            field_ptr as usize,
            isolate,
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
            tag,
            opt_publishing_scope,
        );
    }
}
