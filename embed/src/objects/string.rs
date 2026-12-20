// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-inl.h, src/objects/string.cc, src/objects/string.h
// What libv8.so has in another form than src/objects/string.rs, or alone.

use super::*;
use crate::include::cppgc::allocation::{New_2_2, make_garbage_collected_2_2};
use crate::include::v8_primitive::{
    ExternalOneByteStringResourceVtable, ExternalStringResourceBaseVtable, ExternalStringResourceVtable,
};

rt::forward!(ExternalStringResourceWrapper as New_2_2: new() -> Self = Self::new);

rt::forward!(OneByteStringKey as New<u8>: new(raw_hash_field: i32, chars: ConstVector<u8>, convert: bool) -> Self = Self::new);

rt::forward!(TwoByteStringKey as New<u16>: new(raw_hash_field: i32, chars: ConstVector<u16>, convert: bool) -> Self = Self::new);

impl ExternalString {
    /// Update the pointer cache to the external character array.
    /// The cached pointer is always valid, as the external character array does
    /// not move during lifetime.  Deserialization is the only exception, after
    /// which the pointer cache has to be refreshed.
    #[inline]
    pub unsafe fn update_data_cache(this: *mut Self, isolate: *mut Isolate, resource: *mut ExternalStringResourceBase) {
        if is_heap_object::<ExternalOneByteString, CastTraitsExternalOneByteString>(
            &raw const (*this).base.base.base.base.base,
        ) {
            Self::update_data_cache_impl(this, isolate, resource as *mut ExternalOneByteStringResource);
        } else {
            Self::update_data_cache_impl_external_string_resource(
                this,
                isolate,
                resource as *mut ExternalStringResource,
            );
        }
    }

    #[inline]
    pub unsafe fn update_data_cache_impl(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut ExternalOneByteStringResource,
    ) {
        if Self::is_uncached(this) {
            if ((**(resource as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(
                resource as *const ExternalStringResourceBase,
            ) {
                ExternalOneByteStringResource::update_data_cache(resource);
            }
        } else {
            ExternalPointerMember::store(
                &raw mut (*this).resource_data,
                IsolateForSandbox::new::<Isolate>(isolate),
                ((**(resource as *const *const ExternalOneByteStringResourceVtable)).data)(resource) as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn update_data_cache_impl_external_string_resource(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut ExternalStringResource,
    ) {
        if Self::is_uncached(this) {
            if ((**(resource as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(
                resource as *const ExternalStringResourceBase,
            ) {
                ExternalStringResource::update_data_cache(resource);
            }
        } else {
            ExternalPointerMember::store(
                &raw mut (*this).resource_data,
                IsolateForSandbox::new::<Isolate>(isolate),
                ((**(resource as *const *const ExternalStringResourceVtable)).data)(resource) as usize,
            );
        }
    }
}

impl ExternalOneByteString {
    #[inline]
    pub unsafe fn get_chars(this: *const Self) -> *const u8 {
        let res = Self::resource(this);
        if ExternalString::is_uncached(this as *const ExternalString) {
            if ((**(res as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(
                res as *const ExternalStringResourceBase,
            ) {
                // TODO(solanes): Teach TurboFan/CSA to not bailout to the runtime to
                // avoid this call.
                return ExternalOneByteStringResource::cached_data(res) as *const u8;
            }
        }
        ((**(res as *const *const ExternalOneByteStringResourceVtable)).data)(res) as *const u8
    }
}

impl ExternalTwoByteString {
    #[inline]
    pub unsafe fn get_chars(this: *const Self) -> *const u16 {
        let res = Self::resource(this);
        if ExternalString::is_uncached(this as *const ExternalString) {
            if ((**(res as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(
                res as *const ExternalStringResourceBase,
            ) {
                // TODO(solanes): Teach TurboFan/CSA to not bailout to the runtime to
                // avoid this call.
                return ExternalStringResource::cached_data(res);
            }
        }
        ((**(res as *const *const ExternalStringResourceVtable)).data)(res)
    }
}

impl String {
    /// Externalization.
    pub unsafe fn mark_for_externalization_during_gc(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut ExternalOneByteStringResource,
    ) -> bool {
        let mut raw_hash = Name::raw_hash_field_with_acquire_load_tag(this as *const Name, ACQUIRE_LOAD);
        if Name::is_external_forwarding_index(raw_hash) {
            return false;
        }
        if Name::is_internalized_forwarding_index(raw_hash) {
            let forwarding_index =
                BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash) as i32;
            if !StringForwardingTable::try_update_external_resource::<ExternalOneByteStringResource, true>(
                Isolate::string_forwarding_table(isolate),
                forwarding_index,
                resource,
            ) {
                // The external resource was concurrently updated by another thread.
                return false;
            }
            ((**(resource as *const *const ExternalStringResourceBaseVtable)).unaccount)(
                resource as *mut ExternalStringResourceBase,
                isolate as *mut v8_isolate::Isolate,
            );
            raw_hash = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0>(
                raw_hash, true,
            );
            Name::set_raw_hash_field_with_release_store_tag(this as *mut Name, raw_hash, RELEASE_STORE);
            return true;
        }
        // We need to store the hash in the forwarding table, as all non-external
        // shared strings are in-place internalizable. In case the string gets
        // internalized, we have to ensure that we can get the hash from the
        // forwarding table to satisfy the invariant that all internalized strings
        // have a computed hash value.
        if !Name::is_hash_field_computed(raw_hash) {
            raw_hash = Name::ensure_raw_hash(this as *mut Name);
        }
        ((**(resource as *const *const ExternalStringResourceBaseVtable)).unaccount)(
            resource as *mut ExternalStringResourceBase,
            isolate as *mut v8_isolate::Isolate,
        );
        let forwarding_index =
            StringForwardingTable::add_external_resource_and_hash::<ExternalOneByteStringResource, true>(
                Isolate::string_forwarding_table(isolate),
                <Tagged<Self>>::from_ptr(this),
                resource,
                raw_hash,
            );
        Name::set_raw_hash_field_with_release_store_tag(
            this as *mut Name,
            Name::create_external_forwarding_index(forwarding_index as u32),
            RELEASE_STORE,
        );
        true
    }

    pub unsafe fn mark_for_externalization_during_gc_external_string_resource(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut ExternalStringResource,
    ) -> bool {
        let mut raw_hash = Name::raw_hash_field_with_acquire_load_tag(this as *const Name, ACQUIRE_LOAD);
        if Name::is_external_forwarding_index(raw_hash) {
            return false;
        }
        if Name::is_internalized_forwarding_index(raw_hash) {
            let forwarding_index =
                BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash) as i32;
            if !StringForwardingTable::try_update_external_resource::<ExternalStringResource, false>(
                Isolate::string_forwarding_table(isolate),
                forwarding_index,
                resource,
            ) {
                // The external resource was concurrently updated by another thread.
                return false;
            }
            ((**(resource as *const *const ExternalStringResourceBaseVtable)).unaccount)(
                resource as *mut ExternalStringResourceBase,
                isolate as *mut v8_isolate::Isolate,
            );
            raw_hash = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0>(
                raw_hash, true,
            );
            Name::set_raw_hash_field_with_release_store_tag(this as *mut Name, raw_hash, RELEASE_STORE);
            return true;
        }
        // We need to store the hash in the forwarding table, as all non-external
        // shared strings are in-place internalizable. In case the string gets
        // internalized, we have to ensure that we can get the hash from the
        // forwarding table to satisfy the invariant that all internalized strings
        // have a computed hash value.
        if !Name::is_hash_field_computed(raw_hash) {
            raw_hash = Name::ensure_raw_hash(this as *mut Name);
        }
        ((**(resource as *const *const ExternalStringResourceBaseVtable)).unaccount)(
            resource as *mut ExternalStringResourceBase,
            isolate as *mut v8_isolate::Isolate,
        );
        let forwarding_index = StringForwardingTable::add_external_resource_and_hash::<ExternalStringResource, false>(
            Isolate::string_forwarding_table(isolate),
            <Tagged<Self>>::from_ptr(this),
            resource,
            raw_hash,
        );
        Name::set_raw_hash_field_with_release_store_tag(
            this as *mut Name,
            Name::create_external_forwarding_index(forwarding_index as u32),
            RELEASE_STORE,
        );
        true
    }
}

impl String {
    /// The non-allocating part of make_external().
    pub unsafe fn make_external_with_wrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut ExternalStringResource,
        wrapper: *mut ExternalStringResourceWrapper,
    ) -> bool {
        // Disallow garbage collection to avoid possible GC vs string access deadlock.
        let no_gc = DisallowGarbageCollection::new();
        synchronization_point!(string_view::of(c"MakeExternalTwoByteString"));
        // Externalizing twice leaks the external resource, so it's
        // prohibited by the API.
        let size = HeapObject::size(&raw const (*this).base.base.base); // Byte size of the original string.
        // Abort if size does not allow in-place conversion.
        if size < size_of::<UncachedExternalString>() as i32 {
            return false;
        }
        // Read-only strings cannot be made external, since that would mutate the
        // string.
        if HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base)) {
            return false;
        }
        if Self::is_shared(this) {
            return Self::mark_for_externalization_during_gc_external_string_resource(this, isolate, resource);
        }
        let is_internalized =
            is_heap_object::<InternalizedString, CastTraitsInternalizedString>(&raw const (*this).base.base.base);
        let has_pointers = StringShape::new(<Tagged<Self>>::from_ptr(this)).is_indirect();
        rt::object!(
            mutex_guard = MutexGuardIf::construct(Isolate::internalized_string_access(isolate), is_internalized)
        );
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = compute_external_string_map_no_is_one_byte(isolate, <Tagged<Self>>::from_ptr(this), size);
        // Byte size of the external String object.
        let new_size = HeapObject::size_from_map(&raw const (*this).base.base.base, new_map);
        if has_pointers {
            Heap::notify_object_layout_change(
                Isolate::heap_mut(isolate),
                TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
                &raw const no_gc,
                InvalidateRecordedSlots::new(true),
                InvalidateExternalPointerSlots::new(false),
                new_size,
            );
        }
        if !HeapLayout::in_any_large_space(TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base)) {
            Heap::notify_object_size_change(
                Isolate::heap_mut(isolate),
                TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
                size,
                new_size,
                if has_pointers { ClearRecordedSlots::new(true) } else { ClearRecordedSlots::new(false) },
            );
        } else {
            // We don't need special handling for the combination in_any_large_space &&
            // has_pointers, because indirect strings never get that large.
        }
        // The pointer table slots must be initialized before the new map is
        // installed. Otherwise, a GC marking thread may see the new map before the
        // slots are initialized and attempt to mark the (invalid) table entries as
        // alive.
        ExternalString::init_pointer_table_fields_during_externalization(this as *mut ExternalString, new_map, isolate);
        // We are storing the new map using release store after creating a filler in
        // the notify_object_size_change call for the left-over space to avoid races with
        // the sweeper thread.
        HeapObject::set_map_isolate::<Isolate>(&raw mut (*this).base.base.base, isolate, new_map, RELEASE_STORE);
        let self_ = cast_ptr::<Self, ExternalTwoByteString, Tagged<Self>>(this, SourceLocation::current_if_debug());
        ExternalStringResourceWrapper::set_resource(wrapper, resource as *mut ExternalStringResourceBase);
        ExternalString::set_resource_wrapper(self_.arrow() as *mut ExternalString, isolate, wrapper);
        Heap::register_external_string(Isolate::heap_mut(isolate), <Tagged<Self>>::from_ptr(this));
        // Force regeneration of the hash value.
        if is_internalized {
            Name::ensure_hash(self_.arrow() as *mut Name);
        }
        true
    }

    pub unsafe fn make_external_with_wrapper_external_one_byte_string_resource(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut ExternalOneByteStringResource,
        wrapper: *mut ExternalStringResourceWrapper,
    ) -> bool {
        // Disallow garbage collection to avoid possible GC vs string access deadlock.
        let no_gc = DisallowGarbageCollection::new();
        synchronization_point!(string_view::of(c"MakeExternalOneByteString"));
        // Externalizing twice leaks the external resource, so it's
        // prohibited by the API.
        let size = HeapObject::size(&raw const (*this).base.base.base); // Byte size of the original string.
        // Abort if size does not allow in-place conversion.
        if size < size_of::<UncachedExternalString>() as i32 {
            return false;
        }
        // Read-only strings cannot be made external, since that would mutate the
        // string.
        if HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base)) {
            return false;
        }
        if Self::is_shared(this) {
            return Self::mark_for_externalization_during_gc(this, isolate, resource);
        }
        let is_internalized =
            is_heap_object::<InternalizedString, CastTraitsInternalizedString>(&raw const (*this).base.base.base);
        let has_pointers = StringShape::new(<Tagged<Self>>::from_ptr(this)).is_indirect();
        rt::object!(
            mutex_guard = MutexGuardIf::construct(Isolate::internalized_string_access(isolate), is_internalized)
        );
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = compute_external_string_map_is_one_byte(isolate, <Tagged<Self>>::from_ptr(this), size);
        if !HeapLayout::in_any_large_space(TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base)) {
            // Byte size of the external String object.
            let new_size = HeapObject::size_from_map(&raw const (*this).base.base.base, new_map);
            if has_pointers {
                Heap::notify_object_layout_change(
                    Isolate::heap_mut(isolate),
                    TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
                    &raw const no_gc,
                    InvalidateRecordedSlots::new(true),
                    InvalidateExternalPointerSlots::new(false),
                    new_size,
                );
            }
            Heap::notify_object_size_change(
                Isolate::heap_mut(isolate),
                TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
                size,
                new_size,
                if has_pointers { ClearRecordedSlots::new(true) } else { ClearRecordedSlots::new(false) },
            );
        } else {
            // We don't need special handling for the combination in_any_large_space &&
            // has_pointers, because indirect strings never get that large.
        }
        // The pointer table slots must be initialized before the new map is
        // installed. Otherwise, a GC marking thread may see the new map before the
        // slots are initialized and attempt to mark the (invalid) table entries as
        // alive.
        ExternalString::init_pointer_table_fields_during_externalization(this as *mut ExternalString, new_map, isolate);
        // We are storing the new map using release store after creating a filler in
        // the notify_object_size_change call for the left-over space to avoid races with
        // the sweeper thread.
        HeapObject::set_map_isolate::<Isolate>(&raw mut (*this).base.base.base, isolate, new_map, RELEASE_STORE);
        let self_ = cast_ptr::<Self, ExternalOneByteString, Tagged<Self>>(this, SourceLocation::current_if_debug());
        ExternalStringResourceWrapper::set_resource(wrapper, resource as *mut ExternalStringResourceBase);
        ExternalString::set_resource_wrapper(self_.arrow() as *mut ExternalString, isolate, wrapper);
        Heap::register_external_string(Isolate::heap_mut(isolate), <Tagged<Self>>::from_ptr(this));
        // Force regeneration of the hash value.
        if is_internalized {
            Name::ensure_hash(self_.arrow() as *mut Name);
        }
        true
    }
}

impl ExternalStringResourceWrapper {
    /// Allocates a wrapper that doesn't own a resource yet.
    pub unsafe fn make(isolate: *mut Isolate) -> *mut Self {
        // The inline API fast paths rely on this layout.
        const { assert!(offset_of!(Self, resource) == Internals::EXTERNAL_STRING_RESOURCE_WRAPPER_RESOURCE_OFFSET as usize) };
        const { assert!(size_of::<*mut ExternalStringResourceBase>() == size_of::<usize>()) };
        make_garbage_collected_2_2::<Self>(CppHeap::get_allocation_handle(Heap::cpp_heap(Isolate::heap_mut(isolate))))
    }
}

impl ExternalStringResourceWrapper {
    /// Unaccounts the resource from the isolate and disposes it, if the wrapper
    /// still owns one.
    pub unsafe fn dispose_resource(this: *mut Self) {
        let resource = Self::release_resource(this);
        if resource.is_null() {
            return;
        }
        // Null once the CppHeap is detached, e.g. in its final GC during the
        // isolate's teardown.
        let isolate = Heap::isolate_for_cpp_heap_finalizers(this as *const rt::c_void);
        // The embedder callbacks must not allocate on the V8 heap.
        ((**(resource as *const *const ExternalStringResourceBaseVtable)).unaccount)(
            resource,
            isolate as *mut v8_isolate::Isolate,
        );
        ((**(resource as *const *const ExternalStringResourceBaseVtable)).dispose)(resource);
    }
}
