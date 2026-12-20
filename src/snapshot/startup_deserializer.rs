// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/startup-deserializer.cc, src/snapshot/startup-deserializer.h

use crate::include::v8_platform::TracingController_vtable;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache;
use crate::src::common::globals::GarbageCollector;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::{Heap, heap_iterate_roots_mode};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::spaces::PageIteratorImpl;
use crate::src::logging::counters::Counters;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::deserializer::{Deserializer, deserializer_snapshot_trust_level};
use crate::src::snapshot::serializer_deserializer::SerializerDeserializer;
use crate::src::snapshot::snapshot_data::{SerializedData, SnapshotData};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::tracing::trace_event::{
    AddTraceEvent, ScopedTracer, TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags, kNoId,
};
use crate::src::utils::utils::PrintF;

impl StartupDeserializer {
    /// Deserialize the snapshot into an empty heap.
    pub unsafe fn DeserializeIntoIsolate(this: *mut Self) {
        let mut trace_event_unique_category_group_enabled24 =
            Acquire_Load_isize(StartupDeserializer_DeserializeIntoIsolate_trace_event_unique_atomic24.p()) as usize
                as *const u8;
        if trace_event_unique_category_group_enabled24.is_null() {
            let this_1 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled24 = ((**(this_1 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_1, c"v8".as_ptr()
            );
            Release_Store_isize(
                StartupDeserializer_DeserializeIntoIsolate_trace_event_unique_atomic24.p(),
                trace_event_unique_category_group_enabled24 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer24 = ScopedTracer::new();
        let _trace_event_unique_tracer24 = rt::guard(&raw mut trace_event_unique_tracer24);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled24 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled24,
                c"V8.DeserializeIsolate".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer24,
                trace_event_unique_category_group_enabled24,
                c"V8.DeserializeIsolate".as_ptr(),
                h,
            );
        }
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        rt::local!(histogram_timer, NestedTimedHistogramScope);
        NestedTimedHistogramScope::ctor(
            histogram_timer,
            Counters::snapshot_deserialize_isolate(Isolate::counters(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>,
            ))),
            std::ptr::null_mut::<Isolate>(),
        );
        let _histogram_timer = rt::guard(histogram_timer);
        let _scope =
            rt::scoped(HandleScope::new(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)));
        // No active threads.
        // No active handles.
        // Startup object cache is not yet populated.
        // Builtins are already initialized if Code objects are in RO space.
        Self::DeserializeAndCheckExternalReferenceTable(this);
        Heap::IterateSmiRoots(
            Isolate::heap(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            this as *mut RootVisitor,
        );
        Heap::IterateRoots(
            Isolate::heap(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            this as *mut RootVisitor,
            EnumSet::<i32, i32> { bits_: 708, _of: std::marker::PhantomData },
            heap_iterate_roots_mode::kMainIsolate,
        );
        SerializerDeserializer::IterateStartupObjectCache(
            Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
            this as *mut RootVisitor,
        );
        Heap::IterateWeakRoots(
            Isolate::heap(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            this as *mut RootVisitor,
            EnumSet::<i32, i32> { bits_: 64, _of: std::marker::PhantomData },
        );
        Deserializer::<Isolate>::internal_DeserializeDeferredObjects_4284c(this as *mut Deserializer<Isolate>);
        Deserializer::<Isolate>::internal_PostProcessExposedTrustedObjects_ab96b(this as *mut Deserializer<Isolate>);
        let range_1 = Deserializer::<Isolate>::accessor_infos(this as *const Deserializer<Isolate>);
        for info in rt::values(range_1.begin(), range_1.end()) {
            AccessorInfo::RestoreCallbackRedirectionAfterDeserialization(
                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            );
        }
        let range_2 = Deserializer::<Isolate>::interceptor_infos(this as *const Deserializer<Isolate>);
        for info in rt::values(range_2.begin(), range_2.end()) {
            InterceptorInfo::RestoreCallbackRedirectionAfterDeserialization(
                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            );
        }
        let range_3 = Deserializer::<Isolate>::function_template_infos(this as *const Deserializer<Isolate>);
        for info in rt::values(range_3.begin(), range_3.end()) {
            FunctionTemplateInfo::RestoreCallbackRedirectionAfterDeserialization(
                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            );
        }
        // Flush the instruction cache for the entire code-space. Must happen after
        // builtins deserialization.
        Self::FlushICache(this);
        Heap::set_native_contexts_list(
            Isolate::heap(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>))
                    .undefined_value()
                    .base
                    .base
                    .base,
            ),
        );
        Heap::set_dirty_js_finalization_registries_list(
            Isolate::heap(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>))
                    .undefined_value()
                    .base
                    .base
                    .base,
            ),
        );
        Heap::set_dirty_js_finalization_registries_list_tail(
            Isolate::heap(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>))
                    .undefined_value()
                    .base
                    .base
                    .base,
            ),
        );
        if !Builtins::kCodeObjectsAreInROSpace {
            Builtins::MarkInitialized(Isolate::builtins(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>,
            )));
        }
        Self::LogNewMapEvents(this);
        if Deserializer::<Isolate>::should_rehash(this as *const Deserializer<Isolate>) {
            // Hash seed was initialized in ReadOnlyDeserializer.
            Deserializer::<Isolate>::internal_Rehash_dc94b(this as *mut Deserializer<Isolate>);
        }
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = SnapshotByteSource::length(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            PrintF(c"[Deserializing isolate (%zu bytes) took %0.3f ms]\n".as_ptr(), rt::va!(bytes, ms));
        }
    }
}

pub static StartupDeserializer_DeserializeIntoIsolate_trace_event_unique_atomic24: rt::Global<isize> =
    rt::Global::new(0);

impl StartupDeserializer {
    pub unsafe fn DeserializeAndCheckExternalReferenceTable(this: *mut Self) {
        // Verify that any external reference entries that were deduplicated in the
        // serializer are also deduplicated in this isolate.
        let table =
            Isolate::external_reference_table(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>));
        loop {
            let index =
                SnapshotByteSource::GetUint30(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
            if index == ExternalReferenceTable::kSizeIsolateIndependent as u32 {
                break;
            }
            let encoded_index =
                SnapshotByteSource::GetUint30(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
            let _cmp = CmpEQImpl_usize_usize(
                ExternalReferenceTable::address(table, index),
                ExternalReferenceTable::address(table, encoded_index),
            );
            rt::check!(_cmp, V8_Fatal, c"table->address(index) == table->address(encoded_index)");
        }
    }

    pub unsafe fn LogNewMapEvents(this: *mut Self) {
        if (*v8_flags.p()).log_maps.to_bool() {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::LogAllMaps(Isolate::v8_file_logger(Deserializer::<Isolate>::isolate(
                    this as *const Deserializer<Isolate>,
                )));
            }
        }
    }

    pub unsafe fn FlushICache(this: *mut Self) {
        // The entire isolate is newly deserialized. Simply flush all code pages.
        // Note: This loop needs PageIterator::operator++, which requires including
        // heap-inl.h. We could consider moving this implementation elsewhere to
        // avoid that.
        let range_1 =
            Heap::code_space(Isolate::heap(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)));
        let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
        let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            FlushInstructionCache(
                BasePage::area_start(p as *const BasePage),
                BasePage::area_end(p as *const BasePage).wrapping_sub(BasePage::area_start(p as *const BasePage)),
            );
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
    }
}

/// Initializes an isolate with context-independent data from a given snapshot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartupDeserializer {
    pub base: Deserializer<Isolate>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartupDeserializer_vtable {
    pub destroy: unsafe fn(*mut StartupDeserializer),
    pub delete: unsafe fn(*mut StartupDeserializer),
    pub VisitRootPointers: unsafe fn(*mut StartupDeserializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut StartupDeserializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut StartupDeserializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut StartupDeserializer, usize, usize),
    pub Synchronize: unsafe fn(*mut StartupDeserializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const StartupDeserializer) -> GarbageCollector,
}

impl rt::Destroy for StartupDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartupDeserializer) { StartupDeserializer::dtor(this) }
}

pub static StartupDeserializer_VTABLE: rt::Const<(rt::VTable<StartupDeserializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StartupDeserializer_vtable {
            destroy: StartupDeserializer::dtor,
            delete: |p0| unsafe {
                StartupDeserializer::dtor(p0);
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

impl StartupDeserializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Deserializer::<Isolate>::internal_dtor_3c613(this as *mut Deserializer<Isolate>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, startup_data: *const SnapshotData, can_rehash: bool) {
        Deserializer::<Isolate>::ctor(
            this as *mut Deserializer<Isolate>,
            isolate,
            SnapshotData::UntrustedPayload(startup_data),
            SnapshotData::TrustedPayload(startup_data),
            SerializedData::GetMagicNumber(startup_data as *const SerializedData),
            /* deserializing_user_code */ false,
            can_rehash,
            deserializer_snapshot_trust_level::kTrusted,
        );
        *(this as *mut *const rt::Table) = &raw const StartupDeserializer_VTABLE.0.0.slots as *const rt::Table;
    }
}
