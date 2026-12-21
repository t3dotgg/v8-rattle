// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/shared-heap-deserializer.cc, src/snapshot/shared-heap-deserializer.h

use std::ptr;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::vector::vector_of_with_size;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandleVector, HandleScope};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::snapshot::deserializer::{Deserializer, SnapshotTrustLevel, deserializer_section_isolate};
use crate::src::snapshot::serializer_deserializer::SerializerDeserializer;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};

/// Initializes objects in the shared isolate that are not already included in
/// the startup snapshot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapDeserializer {
    pub base: Deserializer<Isolate>,
}

rt::derives!(SharedHeapDeserializer, base: Deserializer<Isolate>);

impl SharedHeapDeserializer {
    #[inline]
    pub unsafe fn destroy(&self) { Deserializer::<Isolate>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, shared_heap_data: Ptr<SnapshotData>, can_rehash: bool) {
        Deserializer::<Isolate>::construct(
            self,
            isolate,
            shared_heap_data.untrusted_payload(),
            shared_heap_data.trusted_payload(),
            shared_heap_data.get_magic_number(),
            /* deserializing_user_code */ false,
            can_rehash,
            SnapshotTrustLevel::UntrustedWithTrustedSection,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_HEAP_DESERIALIZER_VTABLE));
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
    unsafe fn destroy(this: *mut SharedHeapDeserializer) { SharedHeapDeserializer::destroy(&*this) }
}

pub static SHARED_HEAP_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<SharedHeapDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedHeapDeserializerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Deserializer<Isolate>).visit_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Deserializer<Isolate>).synchronize(SyncTag::from_raw(p1))
            },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

impl SharedHeapDeserializer {
    /// Depending on runtime flags, deserialize shared heap objects into the
    /// Isolate.
    pub unsafe fn deserialize_into_isolate(&self) {
        // Don't deserialize into isolates that don't own their string table. If there
        // are client Isolates, the shared heap object cache should already be
        // populated.
        // TODO(372493838): The shared heap object cache can only contain strings.
        // Update name to reflect this.
        if !self.isolate().owns_string_tables() {
            // DCHECK(!isolate()->shared_heap_object_cache()->empty());
            return;
        }
        let timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() {
            timer.start();
        }
        // DCHECK(isolate()->shared_heap_object_cache()->empty());
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        self.deserialize_fixed_trusted_section();
        SerializerDeserializer::iterate_shared_heap_object_cache(self.isolate(), self.p().cast());
        self.deserialize_string_table();
        self.deserialize_deferred_objects();
        self.deserialize_trusted_section::<{ deserializer_section_isolate::TRUSTED }>();
        self.post_process_exposed_trusted_objects();
        if self.should_rehash() {
            // The hash seed has already been initialized in ReadOnlyDeserializer, thus
            // there is no need to call `HashSeed::initialize_roots(isolate());`.
            self.rehash();
        }
        if V8_FLAGS.profile_deserialization.to_value() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = self.source().length();
            let ms = timer.elapsed().in_milliseconds_f();
            printf(c"[Deserializing shared heap (%zu bytes) took %0.3f ms]\n".p(), rt::va!(bytes, ms));
        }
    }

    pub unsafe fn deserialize_string_table(&self) {
        // See SharedHeapSerializer::serialize_string_table.

        // DCHECK(isolate()->owns_string_tables());
        // Get the string table size.
        let length = self.source().get_uint30() as i32;
        // .. and the contents.
        rt::scoped!(
            DirectHandleVector<InternalizedString>,
            strings = <DirectHandleVector<InternalizedString>>::new(self.isolate())
        );
        strings.reserve(length as usize);
        for _ in 0..length {
            strings.emplace_back_internalized_string(cast::<InternalizedString, HeapObject, _, _>(self.read_object()));
        }
        let t = self.isolate().string_table();
        rt::dcheck!(t.number_of_elements() == 0);
        t.insert_for_isolate_deserialization(
            self.isolate(),
            Ptr::to(&mut vector_of_with_size(strings.data_mut(), strings.size())),
        );
        rt::dcheck!(t.number_of_elements() == length);
    }
}
