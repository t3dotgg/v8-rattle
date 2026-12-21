// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/startup-deserializer.cc, src/snapshot/startup-deserializer.h

use std::marker::PhantomData;
use std::ptr;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::check_eq;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::heap::{IterateRootsMode, SkipRoot};
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::logging::log::log;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::deserializer::{Deserializer, SnapshotTrustLevel};
use crate::src::snapshot::serializer_deserializer::SerializerDeserializer;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, add_trace_event,
};
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};

/// Initializes an isolate with context-independent data from a given snapshot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartupDeserializer {
    pub base: Deserializer<Isolate>,
}

rt::derives!(StartupDeserializer, base: Deserializer<Isolate>);

impl StartupDeserializer {
    #[inline]
    pub unsafe fn destroy(&self) { Deserializer::<Isolate>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, startup_data: Ptr<SnapshotData>, can_rehash: bool) {
        Deserializer::<Isolate>::construct(
            self,
            isolate,
            startup_data.untrusted_payload(),
            startup_data.trusted_payload(),
            startup_data.get_magic_number(),
            /* deserializing_user_code */ false,
            can_rehash,
            SnapshotTrustLevel::Trusted,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STARTUP_DESERIALIZER_VTABLE));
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
    unsafe fn destroy(this: *mut StartupDeserializer) { StartupDeserializer::destroy(&*this) }
}

pub static STARTUP_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<StartupDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StartupDeserializerVtable {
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

#[cfg(not(feature = "libv8.so"))]
impl StartupDeserializer {
    /// Deserialize the snapshot into an empty heap.
    pub unsafe fn deserialize_into_isolate(&self) {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC24.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC24.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.DeserializeIsolate".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.DeserializeIsolate".p(),
                h,
            );
        }
        let timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() {
            timer.start();
        }
        rt::object!(
            histogram_timer = NestedTimedHistogramScope::construct(
                self.isolate().counters().snapshot_deserialize_isolate(),
                Ptr::null()
            )
        );
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        // No active threads.
        // DCHECK_NULL(isolate()->thread_manager()->first_thread_state_in_use());
        // No active handles.
        // DCHECK(isolate()->handle_scope_implementer()->blocks()->empty());
        // Startup object cache is not yet populated.
        // DCHECK(isolate()->startup_object_cache()->empty());
        // Builtins are already initialized if Code objects are in RO space.
        // DCHECK_EQ(isolate()->builtins()->is_initialized(), Builtins::kCodeObjectsAreInROSpace);
        self.deserialize_and_check_external_reference_table();
        self.isolate().heap_mut().iterate_smi_roots(self.p().cast());
        self.isolate().heap_mut().iterate_roots(
            self.p().cast(),
            EnumSet::<SkipRoot, i32> { bits: 708, _of: PhantomData },
            IterateRootsMode::MainIsolate,
        );
        SerializerDeserializer::iterate_startup_object_cache(self.isolate(), self.p().cast());
        self.isolate()
            .heap_mut()
            .iterate_weak_roots(self.p().cast(), EnumSet::<SkipRoot, i32> { bits: 64, _of: PhantomData });
        self.deserialize_deferred_objects();
        self.post_process_exposed_trusted_objects();
        let range = self.accessor_infos();
        for info in rt::values(range.begin(), range.end()) {
            info.restore_callback_redirection_after_deserialization(IsolateForSandbox::from_isolate(self.isolate()));
        }
        let range_2 = self.interceptor_infos();
        for info in rt::values(range_2.begin(), range_2.end()) {
            info.restore_callback_redirection_after_deserialization(IsolateForSandbox::from_isolate(self.isolate()));
        }
        let range_3 = self.function_template_infos();
        for info in rt::values(range_3.begin(), range_3.end()) {
            info.restore_callback_redirection_after_deserialization(IsolateForSandbox::from_isolate(self.isolate()));
        }
        // Flush the instruction cache for the entire code-space. Must happen after
        // builtins deserialization.
        self.flush_i_cache();
        self.isolate().heap_mut().set_native_contexts_list(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base,
        ));
        self.isolate().heap_mut().set_dirty_js_finalization_registries_list(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base,
        ));
        self.isolate().heap_mut().set_dirty_js_finalization_registries_list_tail(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base,
        ));
        if !Builtins::kCodeObjectsAreInROSpace {
            self.isolate().builtins().MarkInitialized();
        }
        self.log_new_map_events();
        if self.should_rehash() {
            // Hash seed was initialized in ReadOnlyDeserializer.
            self.rehash();
        }
        if V8_FLAGS.profile_deserialization.to_value() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = self.source().length();
            let ms = timer.elapsed().in_milliseconds_f();
            printf(c"[Deserializing isolate (%zu bytes) took %0.3f ms]\n".p(), rt::va!(bytes, ms));
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC24: rt::Global<isize> = rt::Global::new(0);

impl StartupDeserializer {
    pub unsafe fn deserialize_and_check_external_reference_table(&self) {
        // Verify that any external reference entries that were deduplicated in the
        // serializer are also deduplicated in this isolate.
        let table = self.isolate().external_reference_table();
        loop {
            let index = self.source().get_uint30();
            if index == ExternalReferenceTable::SIZE_ISOLATE_INDEPENDENT as u32 {
                break;
            }
            let encoded_index = self.source().get_uint30();
            check_eq!(
                table.address(index),
                table.address(encoded_index),
                c"table->address(index) == table->address(encoded_index)"
            );
        }
    }

    pub unsafe fn log_new_map_events(&self) {
        if V8_FLAGS.log_maps.to_value() {
            log!(self.isolate(), log_all_maps());
        }
    }

    pub unsafe fn flush_i_cache(&self) {
        // DCHECK(!deserializing_user_code());
        // The entire isolate is newly deserialized. Simply flush all code pages.
        // Note: This loop needs PageIterator::operator++, which requires including
        // heap-inl.h. We could consider moving this implementation elsewhere to
        // avoid that.
        let range = self.isolate().heap_mut().code_space();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while begin.ne(end) {
            let p = begin.deref();
            flush_instruction_cache(p.area_start(), p.area_end().wrapping_sub(p.area_start()));
            begin.inc_normal_page();
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/startup_deserializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
