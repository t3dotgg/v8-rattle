// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/shared-heap-deserializer.cc, src/snapshot/shared-heap-deserializer.h

use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, HandleScope};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::string_table::StringTable;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::snapshot::deserializer::{Deserializer, SnapshotTrustLevel, deserializer_section_isolate};
use crate::src::snapshot::serializer_deserializer::SerializerDeserializer;
use crate::src::snapshot::snapshot_data::{SerializedData, SnapshotData};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::utils::utils::print_f;

/// Initializes objects in the shared isolate that are not already included in
/// the startup snapshot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapDeserializer {
    pub base: Deserializer<Isolate>,
}

impl SharedHeapDeserializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Deserializer::<Isolate>::destroy(this as *mut Deserializer<Isolate>); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        shared_heap_data: *const SnapshotData,
        can_rehash: bool,
    ) {
        Deserializer::<Isolate>::construct(
            this as *mut Deserializer<Isolate>,
            isolate,
            SnapshotData::untrusted_payload(shared_heap_data),
            SnapshotData::trusted_payload(shared_heap_data),
            SerializedData::get_magic_number(shared_heap_data as *const SerializedData),
            /* deserializing_user_code */ false,
            can_rehash,
            SnapshotTrustLevel::UntrustedWithTrustedSection,
        );
        *(this as *mut *const rt::Table) = &raw const SHARED_HEAP_DESERIALIZER_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapDeserializerVtable {
    pub destroy: unsafe fn(*mut SharedHeapDeserializer),
    pub delete: unsafe fn(*mut SharedHeapDeserializer),
    pub visit_root_pointers: unsafe fn(*mut SharedHeapDeserializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut SharedHeapDeserializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut SharedHeapDeserializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut SharedHeapDeserializer, usize, usize),
    pub synchronize: unsafe fn(*mut SharedHeapDeserializer, u32),
    pub collector: unsafe fn(*const SharedHeapDeserializer) -> i32,
}

impl rt::Destroy for SharedHeapDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedHeapDeserializer) { SharedHeapDeserializer::destroy(this) }
}

pub static SHARED_HEAP_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<SharedHeapDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedHeapDeserializerVtable {
            destroy: SharedHeapDeserializer::destroy,
            delete: |p0| unsafe {
                SharedHeapDeserializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer::<Isolate>::visit_root_pointers::<V8FileLogger>(
                    p0 as *mut Deserializer<Isolate>,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::root(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe {
                Deserializer::<Isolate>::synchronize(p0 as *mut Deserializer<Isolate>, SyncTag::sync_tag(p1))
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

impl SharedHeapDeserializer {
    /// Depending on runtime flags, deserialize shared heap objects into the
    /// Isolate.
    pub unsafe fn deserialize_into_isolate(this: *mut Self) {
        // Don't deserialize into isolates that don't own their string table. If there
        // are client Isolates, the shared heap object cache should already be
        // populated.
        // TODO(372493838): The shared heap object cache can only contain strings.
        // Update name to reflect this.
        if !Isolate::owns_string_tables(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)) {
            return;
        }
        let mut timer = ElapsedTimer::new();
        if (*V8_FLAGS.p()).profile_deserialization.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        let _scope =
            rt::scoped(HandleScope::new(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)));
        Deserializer::<Isolate>::deserialize_fixed_trusted_section(this as *mut Deserializer<Isolate>);
        SerializerDeserializer::iterate_shared_heap_object_cache(
            Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
            this as *mut RootVisitor,
        );
        Self::deserialize_string_table(this);
        Deserializer::<Isolate>::deserialize_deferred_objects(this as *mut Deserializer<Isolate>);
        Deserializer::<Isolate>::deserialize_trusted_section::<V8FileLogger, { deserializer_section_isolate::TRUSTED }>(
            this as *mut Deserializer<Isolate>,
        );
        Deserializer::<Isolate>::post_process_exposed_trusted_objects(this as *mut Deserializer<Isolate>);
        if Deserializer::<Isolate>::should_rehash(this as *const Deserializer<Isolate>) {
            // The hash seed has already been initialized in ReadOnlyDeserializer, thus
            // there is no need to call `HashSeed::initialize_roots(isolate());`.
            Deserializer::<Isolate>::rehash(this as *mut Deserializer<Isolate>);
        }
        if (*V8_FLAGS.p()).profile_deserialization.to_bool() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = SnapshotByteSource::length(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            print_f(c"[Deserializing shared heap (%zu bytes) took %0.3f ms]\n".as_ptr(), rt::va!(bytes, ms));
        }
    }

    pub unsafe fn deserialize_string_table(this: *mut Self) {
        // See SharedHeapSerializer::serialize_string_table.

        // Get the string table size.
        let length =
            SnapshotByteSource::get_uint30(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>)) as i32;
        // .. and the contents.
        rt::scoped!(
            DirectHandleVector<InternalizedString>,
            strings = DirectHandleVector::<InternalizedString>::new(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>
            ))
        );
        DirectHandleVector::<InternalizedString>::reserve(&raw mut strings, length as usize);
        for _ in 0..length {
            DirectHandleVector::<InternalizedString>::emplace_back_internalized_string(
                &raw mut strings,
                cast::<DirectHandle<HeapObject>, DirectHandle<InternalizedString>, InternalizedString, HeapObject>(
                    Deserializer::<Isolate>::read_object::<V8FileLogger>(this as *mut Deserializer<Isolate>),
                ),
            );
        }
        let t = Isolate::string_table(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>));
        StringTable::insert_for_isolate_deserialization(
            t,
            Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
            &vector_of_with_size::<*mut DirectHandle<InternalizedString>, Vector<DirectHandle<InternalizedString>>>(
                DirectHandleVector::<InternalizedString>::data(&raw mut strings),
                DirectHandleVector::<InternalizedString>::size(&raw const strings),
            ),
        );
    }
}
