// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/shared-heap-deserializer.cc, src/snapshot/shared-heap-deserializer.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::vector::base_VectorOf_T_usize_249_a1b3f;
use crate::src::common::globals::GarbageCollector;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, HandleScope};
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::string_table::StringTable;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::snapshot::deserializer::{Deserializer, deserializer_snapshot_trust_level};
use crate::src::snapshot::serializer_deserializer::SerializerDeserializer;
use crate::src::snapshot::snapshot_data::{SerializedData, SnapshotData};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::utils::utils::PrintF;

impl SharedHeapDeserializer {
    /// Depending on runtime flags, deserialize shared heap objects into the
    /// Isolate.
    pub unsafe fn DeserializeIntoIsolate(this: *mut Self) {
        // Don't deserialize into isolates that don't own their string table. If there
        // are client Isolates, the shared heap object cache should already be
        // populated.
        // TODO(372493838): The shared heap object cache can only contain strings.
        // Update name to reflect this.
        if !Isolate::OwnsStringTables(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)) {
            return;
        }
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        let _scope =
            rt::scoped(HandleScope::new(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)));
        Deserializer::<Isolate>::DeserializeFixedTrustedSection(this as *mut Deserializer<Isolate>);
        SerializerDeserializer::IterateSharedHeapObjectCache(
            Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
            this as *mut RootVisitor,
        );
        Self::DeserializeStringTable(this);
        Deserializer::<Isolate>::internal_DeserializeDeferredObjects_4284c(this as *mut Deserializer<Isolate>);
        Deserializer::<Isolate>::internal_DeserializeTrustedSection_35061(this as *mut Deserializer<Isolate>);
        Deserializer::<Isolate>::internal_PostProcessExposedTrustedObjects_ab96b(this as *mut Deserializer<Isolate>);
        if Deserializer::<Isolate>::should_rehash(this as *const Deserializer<Isolate>) {
            // The hash seed has already been initialized in ReadOnlyDeserializer, thus
            // there is no need to call `HashSeed::InitializeRoots(isolate());`.
            Deserializer::<Isolate>::internal_Rehash_dc94b(this as *mut Deserializer<Isolate>);
        }
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = SnapshotByteSource::length(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            PrintF(c"[Deserializing shared heap (%zu bytes) took %0.3f ms]\n".as_ptr(), rt::va!(bytes, ms));
        }
    }

    pub unsafe fn DeserializeStringTable(this: *mut Self) {
        // See SharedHeapSerializer::SerializeStringTable.

        // Get the string table size.
        let length =
            SnapshotByteSource::GetUint30(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>)) as i32;
        // .. and the contents.
        let mut strings = DirectHandleVector::<InternalizedString>::new_T::<Isolate>(Deserializer::<Isolate>::isolate(
            this as *const Deserializer<Isolate>,
        ));
        let _strings = rt::guard(&raw mut strings);
        DirectHandleVector::<InternalizedString>::reserve(&raw mut strings, length as usize);
        for _ in 0..length {
            DirectHandleVector::<InternalizedString>::emplace_back_DirectHandle_InternalizedString(
                &raw mut strings,
                internal_Cast_T_SourceLocation_520_cef79::<HeapObject, InternalizedString>(
                    Deserializer::<Isolate>::internal_ReadObject_c7ca2(this as *mut Deserializer<Isolate>),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        let t = Isolate::string_table(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>));
        StringTable::InsertForIsolateDeserialization(
            t,
            Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
            &base_VectorOf_T_usize_249_a1b3f::<DirectHandle<InternalizedString>>(
                DirectHandleVector::<InternalizedString>::data(&raw mut strings),
                DirectHandleVector::<InternalizedString>::size(&raw const strings),
            ),
        );
    }
}

/// Initializes objects in the shared isolate that are not already included in
/// the startup snapshot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapDeserializer {
    pub base: Deserializer<Isolate>,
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
                Deserializer::<Isolate>::internal_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_2479d(
                    p0 as *mut Deserializer<Isolate>,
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
            Synchronize: |p0, p1| unsafe {
                Deserializer::<Isolate>::internal_Synchronize_SyncTag_70fcf(p0 as *mut Deserializer<Isolate>, p1)
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl SharedHeapDeserializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Deserializer::<Isolate>::internal_dtor_3c613(this as *mut Deserializer<Isolate>);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        shared_heap_data: *const SnapshotData,
        can_rehash: bool,
    ) {
        Deserializer::<Isolate>::ctor(
            this as *mut Deserializer<Isolate>,
            isolate,
            SnapshotData::UntrustedPayload(shared_heap_data),
            SnapshotData::TrustedPayload(shared_heap_data),
            SerializedData::GetMagicNumber(shared_heap_data as *const SerializedData),
            /* deserializing_user_code */ false,
            can_rehash,
            deserializer_snapshot_trust_level::kUntrustedWithTrustedSection,
        );
        *(this as *mut *const rt::Table) = &raw const SharedHeapDeserializer_VTABLE.0.0.slots as *const rt::Table;
    }
}
