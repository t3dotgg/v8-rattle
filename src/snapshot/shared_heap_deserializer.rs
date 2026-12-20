// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/shared-heap-deserializer.cc, src/snapshot/shared-heap-deserializer.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::vector::VectorOf_DirectHandle_InternalizedString;
use crate::src::common::globals::GarbageCollector;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandleVector_InternalizedString, HandleScope};
use crate::src::objects::casting::Cast_f369;
use crate::src::objects::string_table::StringTable;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::snapshot::deserializer::{Deserializer_Isolate, deserializer_isolate_snapshot_trust_level};
use crate::src::snapshot::serializer_deserializer::SerializerDeserializer;
use crate::src::snapshot::snapshot_data::{SerializedData, SnapshotData};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::utils::utils::PrintF;

impl SharedHeapDeserializer {
    pub unsafe fn DeserializeIntoIsolate(this: *mut Self) {
        // Don't deserialize into isolates that don't own their string table. If there
        // are client Isolates, the shared heap object cache should already be
        // populated.
        // TODO(372493838): The shared heap object cache can only contain strings.
        // Update name to reflect this.
        if !Isolate::OwnsStringTables(Deserializer_Isolate::isolate(this as *const Deserializer_Isolate)) {
            return;
        }
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        let _scope = rt::scoped(HandleScope::new(Deserializer_Isolate::isolate(this as *const Deserializer_Isolate)));
        Deserializer_Isolate::DeserializeFixedTrustedSection(this as *mut Deserializer_Isolate);
        SerializerDeserializer::IterateSharedHeapObjectCache(
            Deserializer_Isolate::isolate(this as *const Deserializer_Isolate),
            this as *mut RootVisitor,
        );
        Self::DeserializeStringTable(this);
        Deserializer_Isolate::DeserializeDeferredObjects(this as *mut Deserializer_Isolate);
        Deserializer_Isolate::DeserializeTrustedSection(this as *mut Deserializer_Isolate);
        Deserializer_Isolate::PostProcessExposedTrustedObjects(this as *mut Deserializer_Isolate);
        if Deserializer_Isolate::should_rehash(this as *const Deserializer_Isolate) {
            // The hash seed has already been initialized in ReadOnlyDeserializer, thus
            // there is no need to call `HashSeed::InitializeRoots(isolate());`.
            Deserializer_Isolate::Rehash(this as *mut Deserializer_Isolate);
        }
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = SnapshotByteSource::length(Deserializer_Isolate::source(this as *mut Deserializer_Isolate));
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            PrintF(c"[Deserializing shared heap (%zu bytes) took %0.3f ms]\n".as_ptr(), rt::va!(bytes, ms));
        }
    }

    pub unsafe fn DeserializeStringTable(this: *mut Self) {
        // Get the string table size.
        let length =
            SnapshotByteSource::GetUint30(Deserializer_Isolate::source(this as *mut Deserializer_Isolate)) as i32;
        // .. and the contents.
        let mut strings = DirectHandleVector_InternalizedString::new_Isolate(Deserializer_Isolate::isolate(
            this as *const Deserializer_Isolate,
        ));
        let _strings = rt::guard(&raw mut strings);
        DirectHandleVector_InternalizedString::reserve(&raw mut strings, length as usize);
        for _ in 0..length {
            DirectHandleVector_InternalizedString::emplace_back_DirectHandle_InternalizedString(
                &raw mut strings,
                Cast_f369(
                    Deserializer_Isolate::ReadObject(this as *mut Deserializer_Isolate),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        let t = Isolate::string_table(Deserializer_Isolate::isolate(this as *const Deserializer_Isolate));
        StringTable::InsertForIsolateDeserialization(
            t,
            Deserializer_Isolate::isolate(this as *const Deserializer_Isolate),
            &VectorOf_DirectHandle_InternalizedString(
                DirectHandleVector_InternalizedString::data(&raw mut strings),
                DirectHandleVector_InternalizedString::size(&raw const strings),
            ),
        );
    }
}

// Initializes objects in the shared isolate that are not already included in
// the startup snapshot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapDeserializer {
    pub base: Deserializer_Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapDeserializer_vtable {
    pub destroy: unsafe fn(*mut SharedHeapDeserializer),
    pub delete: unsafe fn(*mut SharedHeapDeserializer),
    pub VisitRootPointers: unsafe fn(*mut SharedHeapDeserializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut SharedHeapDeserializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut SharedHeapDeserializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut SharedHeapDeserializer, usize, usize),
    pub Synchronize: unsafe fn(*mut SharedHeapDeserializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const SharedHeapDeserializer) -> GarbageCollector,
}

impl rt::Destroy for SharedHeapDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedHeapDeserializer) { SharedHeapDeserializer::dtor(this) }
}

pub static SharedHeapDeserializer_VTABLE: rt::Const<(rt::VTable<SharedHeapDeserializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedHeapDeserializer_vtable {
            destroy: SharedHeapDeserializer::dtor,
            delete: |p0| unsafe {
                SharedHeapDeserializer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer_Isolate::VisitRootPointers(
                    p0 as *mut Deserializer_Isolate,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::VisitCompressedRootPointers(
                    p0 as *mut RootVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { Deserializer_Isolate::Synchronize(p0 as *mut Deserializer_Isolate, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl SharedHeapDeserializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Deserializer_Isolate::dtor(this as *mut Deserializer_Isolate); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        shared_heap_data: *const SnapshotData,
        can_rehash: bool,
    ) {
        Deserializer_Isolate::ctor(
            this as *mut Deserializer_Isolate,
            isolate,
            SnapshotData::UntrustedPayload(shared_heap_data),
            SnapshotData::TrustedPayload(shared_heap_data),
            SerializedData::GetMagicNumber(shared_heap_data as *const SerializedData),
            false,
            can_rehash,
            deserializer_isolate_snapshot_trust_level::kUntrustedWithTrustedSection,
        );
        *(this as *mut *const rt::Table) = &raw const SharedHeapDeserializer_VTABLE.0.0.slots as *const rt::Table;
    }
}
