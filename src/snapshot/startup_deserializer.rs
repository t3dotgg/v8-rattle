// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/startup-deserializer.cc, src/snapshot/startup-deserializer.h

use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::check_eq_3;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::{Heap, IterateRootsMode, SkipRoot};
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::spaces::PageIterator;
use crate::src::logging::counters::Counters;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::deserializer::{Deserializer, SnapshotTrustLevel};
use crate::src::snapshot::serializer_deserializer::SerializerDeserializer;
use crate::src::snapshot::snapshot_data::{SerializedData, SnapshotData};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, add_trace_event,
};
use crate::src::utils::utils::print_f;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TracingController;

/// Initializes an isolate with context-independent data from a given snapshot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartupDeserializer {
    pub base: Deserializer<Isolate>,
}

impl StartupDeserializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Deserializer::<Isolate>::destroy(this as *mut Deserializer<Isolate>); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        startup_data: *const SnapshotData,
        can_rehash: bool,
    ) {
        Deserializer::<Isolate>::construct(
            this as *mut Deserializer<Isolate>,
            isolate,
            SnapshotData::untrusted_payload(startup_data),
            SnapshotData::trusted_payload(startup_data),
            SerializedData::get_magic_number(startup_data as *const SerializedData),
            /* deserializing_user_code */ false,
            can_rehash,
            SnapshotTrustLevel::Trusted,
        );
        *(this as *mut *const rt::Table) = rt::table!(STARTUP_DESERIALIZER_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartupDeserializerVtable {
    pub destroy: unsafe fn(*mut StartupDeserializer),
    pub delete: unsafe fn(*mut StartupDeserializer),
    pub visit_root_pointers: unsafe fn(*mut StartupDeserializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut StartupDeserializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut StartupDeserializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut StartupDeserializer, usize, usize),
    pub synchronize: unsafe fn(*mut StartupDeserializer, u32),
    pub collector: unsafe fn(*const StartupDeserializer) -> i32,
}

impl rt::Destroy for StartupDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartupDeserializer) { StartupDeserializer::destroy(this) }
}

pub static STARTUP_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<StartupDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StartupDeserializerVtable {
            destroy: StartupDeserializer::destroy,
            delete: |p0| unsafe {
                StartupDeserializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer::<Isolate>::visit_root_pointers::<V8FileLogger>(
                    p0 as *mut Deserializer<Isolate>,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe {
                Deserializer::<Isolate>::synchronize(p0 as *mut Deserializer<Isolate>, SyncTag::from_raw(p1))
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl StartupDeserializer {
    /// Deserialize the snapshot into an empty heap.
    pub unsafe fn deserialize_into_isolate(this: *mut Self) {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC24.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"v8".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC24.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.DeserializeIsolate".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"V8.DeserializeIsolate".as_ptr(),
                h,
            );
        }
        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        rt::object!(
            histogram_timer = NestedTimedHistogramScope::construct(
                Counters::snapshot_deserialize_isolate(Isolate::counters(Deserializer::<Isolate>::isolate(
                    this as *const Deserializer<Isolate>
                ))),
                std::ptr::null_mut::<Isolate>()
            )
        );
        let _scope =
            rt::scoped(HandleScope::new(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)));
        // No active threads.
        // No active handles.
        // Startup object cache is not yet populated.
        // Builtins are already initialized if Code objects are in RO space.
        Self::deserialize_and_check_external_reference_table(this);
        Heap::iterate_smi_roots(
            Isolate::heap_mut(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            this as *mut RootVisitor,
        );
        Heap::iterate_roots(
            Isolate::heap_mut(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            this as *mut RootVisitor,
            EnumSet::<SkipRoot, i32> { bits: 708, _of: std::marker::PhantomData },
            IterateRootsMode::MainIsolate,
        );
        SerializerDeserializer::iterate_startup_object_cache(
            Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
            this as *mut RootVisitor,
        );
        Heap::iterate_weak_roots(
            Isolate::heap_mut(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            this as *mut RootVisitor,
            EnumSet::<SkipRoot, i32> { bits: 64, _of: std::marker::PhantomData },
        );
        Deserializer::<Isolate>::deserialize_deferred_objects(this as *mut Deserializer<Isolate>);
        Deserializer::<Isolate>::post_process_exposed_trusted_objects(this as *mut Deserializer<Isolate>);
        let range = Deserializer::<Isolate>::accessor_infos(this as *const Deserializer<Isolate>);
        for info in rt::values(range.begin(), range.end()) {
            AccessorInfo::restore_callback_redirection_after_deserialization(
                info.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(Deserializer::<Isolate>::isolate(
                    this as *const Deserializer<Isolate>,
                )),
            );
        }
        let range_2 = Deserializer::<Isolate>::interceptor_infos(this as *const Deserializer<Isolate>);
        for info in rt::values(range_2.begin(), range_2.end()) {
            InterceptorInfo::restore_callback_redirection_after_deserialization(
                info.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(Deserializer::<Isolate>::isolate(
                    this as *const Deserializer<Isolate>,
                )),
            );
        }
        let range_3 = Deserializer::<Isolate>::function_template_infos(this as *const Deserializer<Isolate>);
        for info in rt::values(range_3.begin(), range_3.end()) {
            FunctionTemplateInfo::restore_callback_redirection_after_deserialization(
                info.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(Deserializer::<Isolate>::isolate(
                    this as *const Deserializer<Isolate>,
                )),
            );
        }
        // Flush the instruction cache for the entire code-space. Must happen after
        // builtins deserialization.
        Self::flush_i_cache(this);
        Heap::set_native_contexts_list(
            Isolate::heap_mut(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>))
                    .undefined_value()
                    .base
                    .base
                    .base,
            ),
        );
        Heap::set_dirty_js_finalization_registries_list(
            Isolate::heap_mut(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>))
                    .undefined_value()
                    .base
                    .base
                    .base,
            ),
        );
        Heap::set_dirty_js_finalization_registries_list_tail(
            Isolate::heap_mut(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>))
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
        Self::log_new_map_events(this);
        if Deserializer::<Isolate>::should_rehash(this as *const Deserializer<Isolate>) {
            // Hash seed was initialized in ReadOnlyDeserializer.
            Deserializer::<Isolate>::rehash(this as *mut Deserializer<Isolate>);
        }
        if V8_FLAGS.profile_deserialization.to_bool() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = SnapshotByteSource::length(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            print_f(c"[Deserializing isolate (%zu bytes) took %0.3f ms]\n".as_ptr(), rt::va!(bytes, ms));
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC24: rt::Global<isize> = rt::Global::new(0);

impl StartupDeserializer {
    pub unsafe fn deserialize_and_check_external_reference_table(this: *mut Self) {
        // Verify that any external reference entries that were deduplicated in the
        // serializer are also deduplicated in this isolate.
        let table =
            Isolate::external_reference_table(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>));
        loop {
            let index =
                SnapshotByteSource::get_uint30(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
            if index == ExternalReferenceTable::SIZE_ISOLATE_INDEPENDENT as u32 {
                break;
            }
            let encoded_index =
                SnapshotByteSource::get_uint30(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
            check_eq_3!(
                ExternalReferenceTable::address(table, index),
                ExternalReferenceTable::address(table, encoded_index),
                c"table->address(index) == table->address(encoded_index)"
            );
        }
    }

    pub unsafe fn log_new_map_events(this: *mut Self) {
        if V8_FLAGS.log_maps.to_bool() {
            if V8_FLAGS.log.to_bool() {
                V8FileLogger::log_all_maps(Isolate::v8_file_logger(Deserializer::<Isolate>::isolate(
                    this as *const Deserializer<Isolate>,
                )));
            }
        }
    }

    pub unsafe fn flush_i_cache(this: *mut Self) {
        // The entire isolate is newly deserialized. Simply flush all code pages.
        // Note: This loop needs PageIterator::operator++, which requires including
        // heap-inl.h. We could consider moving this implementation elsewhere to
        // avoid that.
        let range =
            Heap::code_space(Isolate::heap_mut(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)));
        let mut begin = PagedSpaceBase::begin_mut(range as *mut PagedSpaceBase);
        let end = PagedSpaceBase::end_mut(range as *mut PagedSpaceBase);
        while begin.ne(end) {
            let p = PageIterator::deref(&raw mut begin);
            flush_instruction_cache(
                BasePage::area_start(p as *const BasePage),
                BasePage::area_end(p as *const BasePage).wrapping_sub(BasePage::area_start(p as *const BasePage)),
            );
            PageIterator::inc(&raw mut begin);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/startup_deserializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
