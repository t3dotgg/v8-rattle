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
    pub unsafe fn deserialize_into_isolate(&self) {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC24.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(), c"v8".as_ptr()
            ));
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
        // No active handles.
        // Startup object cache is not yet populated.
        // Builtins are already initialized if Code objects are in RO space.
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
