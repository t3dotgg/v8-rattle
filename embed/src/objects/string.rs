// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-inl.h, src/objects/string.cc, src/objects/string.h
// What libv8.so has in another form than src/objects/string.rs, or alone.

use super::*;
use crate::include::v8_isolate;
use crate::include::v8_primitive::{
    ExternalOneByteStringResourceVtable, ExternalStringResourceBaseVtable, ExternalStringResourceVtable,
};

impl ExternalString {
    #[inline]
    pub unsafe fn update_data_cache_impl_external_one_byte_string_resource(
        &self,
        isolate: Ptr<Isolate>,
        resource: Ptr<ExternalOneByteStringResource>,
    ) {
        if self.is_uncached() {
            if ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).is_cacheable)(
                resource.raw() as *const ExternalStringResourceBase
            ) {
                resource.update_data_cache();
            }
        } else {
            self.resource_data.store(
                IsolateForSandbox::from_isolate(isolate),
                Ptr::new(((*resource.cast::<Ptr<ExternalOneByteStringResourceVtable>>()).data)(resource.raw())).raw()
                    as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn update_data_cache_impl_external_string_resource(
        &self,
        isolate: Ptr<Isolate>,
        resource: Ptr<ExternalStringResource>,
    ) {
        if self.is_uncached() {
            if ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).is_cacheable)(
                resource.raw() as *const ExternalStringResourceBase
            ) {
                resource.update_data_cache();
            }
        } else {
            self.resource_data.store(
                IsolateForSandbox::from_isolate(isolate),
                Ptr::new(((*resource.cast::<Ptr<ExternalStringResourceVtable>>()).data)(resource.raw())).raw() as usize,
            );
        }
    }
}

impl ExternalOneByteString {
    #[inline]
    pub unsafe fn get_chars(&self) -> Ptr<u8> {
        let res = self.resource();
        if self.is_uncached() {
            if ((*res.cast::<Ptr<ExternalStringResourceBaseVtable>>()).is_cacheable)(
                res.raw() as *const ExternalStringResourceBase
            ) {
                // TODO(solanes): Teach TurboFan/CSA to not bailout to the runtime to
                // avoid this call.
                return res.cached_data().cast();
            }
        }
        Ptr::new(((*res.cast::<Ptr<ExternalOneByteStringResourceVtable>>()).data)(res.raw()) as *mut u8)
    }
}

impl ExternalTwoByteString {
    #[inline]
    pub unsafe fn get_chars(&self) -> Ptr<u16> {
        let res = self.resource();
        if self.is_uncached() {
            if ((*res.cast::<Ptr<ExternalStringResourceBaseVtable>>()).is_cacheable)(
                res.raw() as *const ExternalStringResourceBase
            ) {
                // TODO(solanes): Teach TurboFan/CSA to not bailout to the runtime to
                // avoid this call.
                return res.cached_data();
            }
        }
        Ptr::new(((*res.cast::<Ptr<ExternalStringResourceVtable>>()).data)(res.raw()))
    }
}

impl String {
    /// Externalization.
    pub unsafe fn mark_for_externalization_during_gc(
        &self,
        isolate: Ptr<Isolate>,
        resource: Ptr<ExternalOneByteStringResource>,
    ) -> bool {
        let mut raw_hash = self.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if Name::is_external_forwarding_index(raw_hash) {
            return false;
        }
        if Name::is_internalized_forwarding_index(raw_hash) {
            let forwarding_index =
                BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash) as i32;
            if !isolate.string_forwarding_table().try_update_external_resource::<_, true>(forwarding_index, resource) {
                // The external resource was concurrently updated by another thread.
                return false;
            }
            ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).unaccount)(
                resource.raw() as *mut ExternalStringResourceBase,
                isolate.raw() as *mut v8_isolate::Isolate,
            );
            raw_hash = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }>(
                raw_hash, true,
            );
            self.set_raw_hash_field_with_release_store_tag(raw_hash, RELEASE_STORE);
            return true;
        }
        // We need to store the hash in the forwarding table, as all non-external
        // shared strings are in-place internalizable. In case the string gets
        // internalized, we have to ensure that we can get the hash from the
        // forwarding table to satisfy the invariant that all internalized strings
        // have a computed hash value.
        if !Name::is_hash_field_computed(raw_hash) {
            raw_hash = self.ensure_raw_hash();
        }
        ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).unaccount)(
            resource.raw() as *mut ExternalStringResourceBase,
            isolate.raw() as *mut v8_isolate::Isolate,
        );
        let forwarding_index = isolate.string_forwarding_table().add_external_resource_and_hash::<_, true>(
            Tagged::from_ptr(self.p()),
            resource,
            raw_hash,
        );
        self.set_raw_hash_field_with_release_store_tag(
            Name::create_external_forwarding_index(forwarding_index as u32),
            RELEASE_STORE,
        );
        true
    }

    pub unsafe fn mark_for_externalization_during_gc_external_string_resource(
        &self,
        isolate: Ptr<Isolate>,
        resource: Ptr<ExternalStringResource>,
    ) -> bool {
        let mut raw_hash = self.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if Name::is_external_forwarding_index(raw_hash) {
            return false;
        }
        if Name::is_internalized_forwarding_index(raw_hash) {
            let forwarding_index =
                BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash) as i32;
            if !isolate.string_forwarding_table().try_update_external_resource::<_, false>(forwarding_index, resource) {
                // The external resource was concurrently updated by another thread.
                return false;
            }
            ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).unaccount)(
                resource.raw() as *mut ExternalStringResourceBase,
                isolate.raw() as *mut v8_isolate::Isolate,
            );
            raw_hash = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }>(
                raw_hash, true,
            );
            self.set_raw_hash_field_with_release_store_tag(raw_hash, RELEASE_STORE);
            return true;
        }
        // We need to store the hash in the forwarding table, as all non-external
        // shared strings are in-place internalizable. In case the string gets
        // internalized, we have to ensure that we can get the hash from the
        // forwarding table to satisfy the invariant that all internalized strings
        // have a computed hash value.
        if !Name::is_hash_field_computed(raw_hash) {
            raw_hash = self.ensure_raw_hash();
        }
        ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).unaccount)(
            resource.raw() as *mut ExternalStringResourceBase,
            isolate.raw() as *mut v8_isolate::Isolate,
        );
        let forwarding_index = isolate.string_forwarding_table().add_external_resource_and_hash::<_, false>(
            Tagged::from_ptr(self.p()),
            resource,
            raw_hash,
        );
        self.set_raw_hash_field_with_release_store_tag(
            Name::create_external_forwarding_index(forwarding_index as u32),
            RELEASE_STORE,
        );
        true
    }
}

impl String {
    /// The non-allocating part of make_external().
    pub unsafe fn make_external_with_wrapper(
        &self,
        isolate: Ptr<Isolate>,
        resource: Ptr<ExternalStringResource>,
        wrapper: Ptr<ExternalStringResourceWrapper>,
    ) -> bool {
        // Disallow garbage collection to avoid possible GC vs string access deadlock.
        let no_gc = DisallowGarbageCollection::new();
        synchronization_point!(string_view::of(c"MakeExternalTwoByteString"));
        // Externalizing twice leaks the external resource, so it's
        // prohibited by the API.
        let size = self.size(); // Byte size of the original string.
        // Abort if size does not allow in-place conversion.
        if size < size_of::<UncachedExternalString>() as i32 {
            return false;
        }
        // Read-only strings cannot be made external, since that would mutate the
        // string.
        if HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(self.base.base.base.p())) {
            return false;
        }
        if self.is_shared() {
            return self.mark_for_externalization_during_gc_external_string_resource(isolate, resource);
        }
        let is_internalized =
            is_heap_object::<InternalizedString, CastTraitsInternalizedString>(self.base.base.base.p());
        let has_pointers = StringShape::new(Tagged::from_ptr(self.p())).is_indirect();
        rt::object!(mutex_guard = MutexGuardIf::construct(isolate.internalized_string_access(), is_internalized));
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = compute_external_string_map_no_is_one_byte(isolate, Tagged::from_ptr(self.p()), size);
        // Byte size of the external String object.
        let new_size = self.size_from_map(new_map);
        if has_pointers {
            isolate.heap_mut().notify_object_layout_change(
                TaggedHeapObject::from_heap_object(self.base.base.base.p()),
                no_gc.p(),
                InvalidateRecordedSlots::new(true),
                InvalidateExternalPointerSlots::new(false),
                new_size,
            );
        }
        if !HeapLayout::in_any_large_space(TaggedHeapObject::from_heap_object(self.base.base.base.p())) {
            isolate.heap_mut().notify_object_size_change(
                TaggedHeapObject::from_heap_object(self.base.base.base.p()),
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
        self.p().cast::<ExternalString>().init_pointer_table_fields_during_externalization(new_map, isolate);
        // We are storing the new map using release store after creating a filler in
        // the notify_object_size_change call for the left-over space to avoid races with
        // the sweeper thread.
        self.set_map_isolate::<Isolate>(isolate, new_map, RELEASE_STORE);
        let self_ = cast_ptr::<ExternalTwoByteString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug());
        wrapper.set_resource(resource.cast());
        self_.set_resource_wrapper(isolate, wrapper);
        isolate.heap_mut().register_external_string(Tagged::from_ptr(self.p()));
        // Force regeneration of the hash value.
        if is_internalized {
            self_.ensure_hash();
        }
        true
    }

    pub unsafe fn make_external_with_wrapper_external_one_byte_string_resource(
        &self,
        isolate: Ptr<Isolate>,
        resource: Ptr<ExternalOneByteStringResource>,
        wrapper: Ptr<ExternalStringResourceWrapper>,
    ) -> bool {
        // Disallow garbage collection to avoid possible GC vs string access deadlock.
        let no_gc = DisallowGarbageCollection::new();
        synchronization_point!(string_view::of(c"MakeExternalOneByteString"));
        // Externalizing twice leaks the external resource, so it's
        // prohibited by the API.
        let size = self.size(); // Byte size of the original string.
        // Abort if size does not allow in-place conversion.
        if size < size_of::<UncachedExternalString>() as i32 {
            return false;
        }
        // Read-only strings cannot be made external, since that would mutate the
        // string.
        if HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(self.base.base.base.p())) {
            return false;
        }
        if self.is_shared() {
            return self.mark_for_externalization_during_gc(isolate, resource);
        }
        let is_internalized =
            is_heap_object::<InternalizedString, CastTraitsInternalizedString>(self.base.base.base.p());
        let has_pointers = StringShape::new(Tagged::from_ptr(self.p())).is_indirect();
        rt::object!(mutex_guard = MutexGuardIf::construct(isolate.internalized_string_access(), is_internalized));
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = compute_external_string_map_is_one_byte(isolate, Tagged::from_ptr(self.p()), size);
        if !HeapLayout::in_any_large_space(TaggedHeapObject::from_heap_object(self.base.base.base.p())) {
            // Byte size of the external String object.
            let new_size = self.size_from_map(new_map);
            if has_pointers {
                isolate.heap_mut().notify_object_layout_change(
                    TaggedHeapObject::from_heap_object(self.base.base.base.p()),
                    no_gc.p(),
                    InvalidateRecordedSlots::new(true),
                    InvalidateExternalPointerSlots::new(false),
                    new_size,
                );
            }
            isolate.heap_mut().notify_object_size_change(
                TaggedHeapObject::from_heap_object(self.base.base.base.p()),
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
        self.p().cast::<ExternalString>().init_pointer_table_fields_during_externalization(new_map, isolate);
        // We are storing the new map using release store after creating a filler in
        // the notify_object_size_change call for the left-over space to avoid races with
        // the sweeper thread.
        self.set_map_isolate::<Isolate>(isolate, new_map, RELEASE_STORE);
        let self_ = cast_ptr::<ExternalOneByteString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug());
        wrapper.set_resource(resource.cast());
        self_.set_resource_wrapper(isolate, wrapper);
        isolate.heap_mut().register_external_string(Tagged::from_ptr(self.p()));
        // Force regeneration of the hash value.
        if is_internalized {
            self_.ensure_hash();
        }
        true
    }
}

impl ExternalStringResourceWrapper {
    /// Unaccounts the resource from the isolate and disposes it, if the wrapper
    /// still owns one.
    pub unsafe fn dispose_resource(&self) {
        let resource = self.release_resource();
        if resource.is_null() {
            return;
        }
        // Null once the CppHeap is detached, e.g. in its final GC during the
        // isolate's teardown.
        let isolate = Heap::isolate_for_cpp_heap_finalizers(self.p().cast());
        // The embedder callbacks must not allocate on the V8 heap.
        ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).unaccount)(
            resource.raw(),
            isolate.raw() as *mut v8_isolate::Isolate,
        );
        ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).dispose)(resource.raw());
    }
}
