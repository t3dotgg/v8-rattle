// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/startup-deserializer.cc, src/snapshot/startup-deserializer.h
// What libv8.so has in another form than src/snapshot/startup_deserializer.rs, or alone.

use super::*;
use crate::include::v8_platform::TracingControllerVtable;

impl StartupDeserializer {
    /// Deserialize the snapshot into an empty heap.
    pub unsafe fn deserialize_into_isolate(this: *mut Self) {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC24.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"v8".as_ptr()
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
