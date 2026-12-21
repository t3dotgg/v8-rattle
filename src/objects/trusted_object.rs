// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/trusted-object-inl.h, src/objects/trusted-object.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::atomic::{__atomic_base, atomic, memory_order_};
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
use crate::src::sandbox::trusted_pointer_tag::{UNPUBLISHED_TRUSTED_POINTER_TAG, trusted_pointer_tag_from_instance_type};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedObject {
    pub base: HeapObject,
}

rt::derives!(TrustedObject, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExposedTrustedObject {
    pub base: TrustedObject,
    /// The 'self' indirect pointer is only available when the sandbox is enabled.
    /// Otherwise, these objects are referenced through direct pointers.
    pub self_trusted_pointer: atomic<u32, __atomic_base<u32>>,
}

rt::derives!(ExposedTrustedObject, base: TrustedObject);

impl TrustedObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(&self, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>) {
        HeapObject::construct(self, map);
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
    pub unsafe fn read_protected_pointer_field<T: Copy>(&self, offset: i32) -> Tagged<T> {
        TaggedField::<T, 0, TrustedSpaceCompressionScheme>::load_2(
            TaggedHeapObject::from_heap_object(self.p().cast()),
            offset,
        )
    }

    #[inline]
    pub unsafe fn write_protected_pointer_field(&self, offset: i32, value: Tagged<Self>) {
        TaggedField::<Self, 0, TrustedSpaceCompressionScheme>::store_i32(
            TaggedHeapObject::from_heap_object(self.p().cast()),
            offset,
            value,
        );
    }

    #[inline]
    pub unsafe fn is_protected_pointer_field_empty(&self, offset: i32) -> bool {
        TaggedField::<Object, 0, TrustedSpaceCompressionScheme>::load_2::<TaggedObject>(
            TaggedHeapObject::from_heap_object(self.p().cast()),
            offset,
        )
        .eq(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn clear_protected_pointer_field(&self, offset: i32) {
        TaggedField::<Object, 0, TrustedSpaceCompressionScheme>::store_i32(
            TaggedHeapObject::from_heap_object(self.p().cast()),
            offset,
            TaggedObject::from_tagged_impl(Smi::zero().base),
        );
    }

    #[inline]
    pub unsafe fn raw_protected_pointer_field(&self, byte_offset: i32) -> ProtectedPointerSlot {
        ProtectedPointerSlot::new(self.field_address(byte_offset as usize))
    }

    #[inline]
    pub unsafe fn raw_protected_maybe_object_field(&self, byte_offset: i32) -> ProtectedMaybeObjectSlot {
        ProtectedMaybeObjectSlot::with_ptr(self.field_address(byte_offset as usize))
    }
}

impl ExposedTrustedObject {
    #[inline]
    pub unsafe fn construct(&self, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>) {
        TrustedObject::construct(self, map);
        self.m().self_trusted_pointer = atomic::<u32, __atomic_base<u32>>::new();
    }

    /// Initializes this object by allocating its pointer table entry. This
    /// initializer function immediately makes the trusted object accessible from
    /// within the sandbox ("publishes" it). If that is undesirable (e.g. because
    /// the object may be in an inconsistent state or require addition
    /// validation), use the InitDontPublish variant instead.
    #[inline]
    pub unsafe fn init_and_publish(&self, isolate: Ptr<Isolate>) {
        self.init_self_trusted_pointer_field(
            self.self_trusted_pointer.p(),
            IsolateForSandbox::from_isolate(isolate),
            isolate.trusted_pointer_publishing_scope(),
        );
    }
}

rt::forward!(ExposedTrustedObject as InitAndPublish<Isolate>: init_and_publish(&self, isolate: Ptr<Isolate>) = Self::init_and_publish);

impl ExposedTrustedObject {
    #[inline]
    pub unsafe fn init_and_publish_local_isolate(&self, isolate: Ptr<LocalIsolate>) {
        // Background threads using LocalIsolates don't use
        // TrustedPointerPublishingScopes.
        self.init_self_trusted_pointer_field(
            self.self_trusted_pointer.p(),
            IsolateForSandbox::from_local_isolate(isolate),
            Ptr::null(),
        );
    }
}

rt::forward!(ExposedTrustedObject as InitAndPublish<LocalIsolate>: init_and_publish(&self, isolate: Ptr<LocalIsolate>) = Self::init_and_publish_local_isolate);

impl ExposedTrustedObject {
    /// Initializes this object by allocating its pointer table entry, but doesn't
    /// yet make the object accessible from within the sandbox. This is achieved
    /// by using a special "unpublished" tag for the table entry, which causes any
    /// access to the object via the table (so from within the sandbox) to fail
    /// the type check. The object will need to be published manually before it
    /// can be used by calling the Publish method.
    #[inline]
    pub unsafe fn init_dont_publish(&self, isolate: Ptr<Isolate>) {
        init_self_trusted_pointer_field(
            self.self_trusted_pointer.p().raw() as usize,
            IsolateForSandbox::from_isolate(isolate),
            TaggedHeapObject::from_heap_object(self.base.base.p()),
            UNPUBLISHED_TRUSTED_POINTER_TAG,
            isolate.trusted_pointer_publishing_scope(),
        );
    }
}

rt::forward!(ExposedTrustedObject as InitDontPublish<Isolate>: init_dont_publish(&self, isolate: Ptr<Isolate>) = Self::init_dont_publish);

impl ExposedTrustedObject {
    #[inline]
    pub unsafe fn init_dont_publish_local_isolate(&self, isolate: Ptr<LocalIsolate>) {
        init_self_trusted_pointer_field(
            self.self_trusted_pointer.p().raw() as usize,
            IsolateForSandbox::from_local_isolate(isolate),
            TaggedHeapObject::from_heap_object(self.base.base.p()),
            UNPUBLISHED_TRUSTED_POINTER_TAG,
            Ptr::null(),
        );
    }
}

rt::forward!(ExposedTrustedObject as InitDontPublish<LocalIsolate>: init_dont_publish(&self, isolate: Ptr<LocalIsolate>) = Self::init_dont_publish_local_isolate);

impl ExposedTrustedObject {
    /// Publishes this object so it becomes accessible from within the sandbox.
    ///
    /// This is only needed if the object was initialized without publishing it,
    /// in which case its pointer table entry will not be usable (as it uses an
    /// invalid type tag) until this method is called.
    #[inline]
    pub unsafe fn publish(&self, isolate: Ptr<Isolate>) {
        self.publish_isolate_for_sandbox(IsolateForSandbox::from_isolate(isolate));
    }

    #[inline]
    pub unsafe fn publish_isolate_for_sandbox(&self, isolate: IsolateForSandbox) {
        rt::dcheck!(!self.is_published(isolate));
        // Currently only non-shared objects can be unpublished. We could change that
        // in the future, which would probably require a new shared+unpublished tag.
        rt::dcheck!(!HeapLayout::in_any_shared_space(TaggedHeapObject::from_heap_object(self.base.base.p())));
        let instance_type = self.map().instance_type();
        let tag = trusted_pointer_tag_from_instance_type(instance_type, SharedFlag::new(false));
        let handle = self.self_trusted_pointer.load(memory_order_::ACQUIRE);
        let table = isolate.get_trusted_pointer_table_for(CppHeapPointerTagRange::new(tag));
        table.publish(handle, tag);
    }

    /// Undoes earlier publishing of this object, making it inaccessible from
    /// within the sandbox.
    /// This is recommended when a trusted object is no longer used, e.g. the old
    /// backing store of a growable table.
    #[inline]
    pub unsafe fn unpublish(&self, isolate: IsolateForSandbox) {
        rt::dcheck!(self.is_published(isolate));
        // Currently only non-shared objects can be unpublished. We could change that
        // in the future, which would probably require a new shared+unpublished tag.
        rt::dcheck!(!HeapLayout::in_any_shared_space(TaggedHeapObject::from_heap_object(self.base.base.p())));
        let instance_type = self.map().instance_type();
        let tag = trusted_pointer_tag_from_instance_type(instance_type, SharedFlag::new(false));
        let handle = self.self_trusted_pointer.load(memory_order_::ACQUIRE);
        let table = isolate.get_trusted_pointer_table_for(CppHeapPointerTagRange::new(tag));
        table.unpublish(handle);
    }

    /// Returns true if this trusted object is "published", i.e. accessible from
    /// within the sandbox via the trusted pointer table.
    #[inline]
    pub unsafe fn is_published(&self, isolate: IsolateForSandbox) -> bool {
        let instance_type = self.map().instance_type();
        let tag = trusted_pointer_tag_from_instance_type(instance_type, SharedFlag::new(false));
        !TrustedPointerField::is_trusted_pointer_field_unpublished(
            TaggedHeapObject::from_heap_object(self.base.base.p()),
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
    pub unsafe fn self_trusted_pointer_handle(&self) -> u32 { self.self_trusted_pointer.load(memory_order_::RELAXED) }

    #[inline]
    pub unsafe fn init_self_trusted_pointer_field(
        &self,
        field_ptr: Ptr<atomic<u32, __atomic_base<u32>>>,
        isolate: IsolateForSandbox,
        opt_publishing_scope: Ptr<TrustedPointerPublishingScope>,
    ) {
        let instance_type = self.map().instance_type();
        let shared =
            SharedFlag::new(HeapLayout::in_any_shared_space(TaggedHeapObject::from_heap_object(self.base.base.p())));
        let tag = trusted_pointer_tag_from_instance_type(instance_type, shared);
        init_self_trusted_pointer_field(
            field_ptr.raw() as usize,
            isolate,
            TaggedHeapObject::from_heap_object(self.base.base.p()),
            tag,
            opt_publishing_scope,
        );
    }
}
