// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot.cc, src/snapshot/snapshot.h
// What libv8.so has in another form than src/snapshot/snapshot.rs, or alone.

use super::*;
use crate::include::v8_platform::TracingControllerVtable;

impl Snapshot {
    /// Serializes the given isolate and contexts. Each context may have an
    /// associated callback to serialize internal fields. The default context must
    /// be passed at index 0.
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        contexts: Ptr<VectorContextTagged>,
        embedder_fields_serializers: Ptr<
            vector<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>,
        >,
        safepoint_scope: Ptr<SafepointScope>,
        no_gc: Ptr<DisallowGarbageCollection>,
        flags: Flags<u32, u32, u32>,
    ) -> StartupData {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC411.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(), c"v8".as_ptr()
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC411.p().raw(),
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
                c"V8.SnapshotCreate".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.SnapshotCreate".p(),
                h,
            );
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        flags.bitor_assign(Self::ALLOW_SERIALIZING_ALL_TRUSTED_OBJECTS);
        let num_contexts = contexts.size() as i32;
        let profile = V8_FLAGS.profile_deserialization.to_value();
        let timer = ElapsedTimer::new();
        let mut ro_ms: f64 = 0.0;
        let mut startup_ms: f64 = 0.0;
        let mut shared_heap_ms: f64 = 0.0;
        rt::scoped!(vector<f64, allocator<f64>>, context_ms = vector::<f64, allocator<f64>>::with_n_and_value_2(num_contexts as usize, Ptr::to(&mut 0.0)));
        if profile {
            timer.start();
        }
        rt::object!(read_only_serializer = ReadOnlySerializer::construct(isolate, flags));
        read_only_serializer.serialize();
        if profile {
            ro_ms += timer.elapsed().in_milliseconds_f();
        }
        // TODO(v8:6593): generalize rehashing, and remove this flag.
        let mut can_be_rehashed = read_only_serializer.can_be_rehashed();
        rt::object!(shared_heap_serializer = SharedHeapSerializer::construct(isolate, flags));
        if profile {
            timer.restart();
        }
        rt::object!(startup_serializer = StartupSerializer::construct(isolate, flags, shared_heap_serializer));
        startup_serializer.serialize_strong_references(no_gc);
        if profile {
            startup_ms += timer.elapsed().in_milliseconds_f();
        }
        // Serialize each context with a new serializer.
        rt::scoped!(
            vector<Ptr<SnapshotData>, allocator<Ptr<SnapshotData>>>,
            context_snapshots = vector::<Ptr<SnapshotData>, allocator<Ptr<SnapshotData>>>::new()
        );
        context_snapshots.reserve(num_contexts as usize);
        rt::scoped!(vector<i32, allocator<i32>>, context_allocation_sizes = vector::<i32, allocator<i32>>::new());
        for i in 0..num_contexts {
            if profile {
                timer.restart();
            }
            rt::object!(
                context_serializer = ContextSerializer::construct(
                    isolate,
                    flags,
                    startup_serializer,
                    *embedder_fields_serializers.index(i as usize)
                )
            );
            context_serializer.serialize(contexts.at_mut(i as usize), no_gc);
            can_be_rehashed = can_be_rehashed && context_serializer.can_be_rehashed();
            context_snapshots.push_back_move({
                let p = rt::operator_new(size_of::<SnapshotData>()).cast::<SnapshotData>();
                p.construct(context_serializer.cast());
                p
            });
            if profile {
                *context_ms.index_mut(i as usize).m() = timer.elapsed().in_milliseconds_f();
            }
            if V8_FLAGS.serialization_statistics.to_value() {
                context_allocation_sizes.push_back_move(context_serializer.total_allocation_size());
            }
        }
        if profile {
            timer.restart();
        }
        startup_serializer.serialize_weak_references_and_deferred();
        can_be_rehashed = can_be_rehashed && startup_serializer.can_be_rehashed();
        startup_serializer.check_no_dirty_finalization_registries();
        if profile {
            startup_ms += timer.elapsed().in_milliseconds_f();
            timer.restart();
        }
        shared_heap_serializer.finalize_serialization();
        can_be_rehashed = can_be_rehashed && shared_heap_serializer.can_be_rehashed();
        if profile {
            shared_heap_ms += timer.elapsed().in_milliseconds_f();
        }
        if V8_FLAGS.serialization_statistics.to_value() {
            // The shared heap snapshot can be empty, no problem.
            // DCHECK_NE(shared_heap_serializer.total_allocation_size(), 0);
            let mut per_isolate_allocation_size = startup_serializer.total_allocation_size();
            let per_process_allocation_size = read_only_serializer.total_allocation_size();
            // TODO(jgruber): At snapshot-generation time we don't know whether the
            // shared heap snapshot will actually be shared at runtime, or if it will
            // be deserialized into each isolate. Conservatively account to per-isolate
            // memory here.
            per_isolate_allocation_size =
                per_isolate_allocation_size.wrapping_add(shared_heap_serializer.total_allocation_size());
            // These prints must match the regexp in test/memory/Memory.json
            printf(c"Deserialization will allocate:\n".p(), rt::va!());
            printf(c"%10d bytes per process\n".p(), rt::va!(per_process_allocation_size));
            printf(c"%10d bytes per isolate\n".p(), rt::va!(per_isolate_allocation_size));
            for i in 0..num_contexts {
                printf(
                    c"%10d bytes per context #%d\n".p(),
                    rt::va!(*context_allocation_sizes.index_mut(i as usize), i),
                );
            }
            printf(c"\n".p(), rt::va!());
        }
        if profile {
            timer.restart();
        }
        rt::object!(read_only_snapshot = SnapshotData::construct(read_only_serializer.cast()));
        if profile {
            ro_ms += timer.elapsed().in_milliseconds_f();
            timer.restart();
        }
        rt::object!(shared_heap_snapshot = SnapshotData::construct(shared_heap_serializer.cast()));
        if profile {
            shared_heap_ms += timer.elapsed().in_milliseconds_f();
            timer.restart();
        }
        rt::object!(startup_snapshot = SnapshotData::construct(startup_serializer.cast()));
        if profile {
            startup_ms += timer.elapsed().in_milliseconds_f();
            printf(
                c"[Serializing read-only space (%d bytes) took %0.3f ms]\n".p(),
                rt::va!(read_only_snapshot.raw_data().length(), ro_ms),
            );
            printf(
                c"[Serializing isolate (%d bytes) took %0.3f ms]\n".p(),
                rt::va!(startup_snapshot.raw_data().length(), startup_ms),
            );
            printf(
                c"[Serializing shared heap (%d bytes) took %0.3f ms]\n".p(),
                rt::va!(shared_heap_snapshot.raw_data().length(), shared_heap_ms),
            );
            for i in 0..num_contexts {
                printf(
                    c"[Serializing context #%d (%d bytes) took %0.3f ms]\n".p(),
                    rt::va!(
                        i,
                        (*context_snapshots.index_mut(i as usize)).raw_data().length(),
                        *context_ms.index_mut(i as usize)
                    ),
                );
            }
        }
        let mut result = SnapshotImpl::create_snapshot_blob(
            startup_snapshot,
            read_only_snapshot,
            shared_heap_snapshot,
            context_snapshots.p(),
            can_be_rehashed,
        );
        let begin = context_snapshots.begin_mut();
        let end = context_snapshots.end_mut();
        while !eq_wrap_iter(begin, end) {
            let ptr = *begin.deref();
            if !ptr.is_null() {
                ptr.delete();
            }
            begin.inc();
        }
        check!(Self::verify_checksum(result.p()), c"Snapshot::VerifyChecksum(&result)");
        result
    }
}

impl SnapshotImpl {
    pub unsafe fn create_snapshot_blob(
        startup_snapshot_in: Ptr<SnapshotData>,
        read_only_snapshot_in: Ptr<SnapshotData>,
        shared_heap_snapshot_in: Ptr<SnapshotData>,
        context_snapshots_in: Ptr<vector<Ptr<SnapshotData>, allocator<Ptr<SnapshotData>>>>,
        can_be_rehashed: bool,
    ) -> StartupData {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC537.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(), c"v8".as_ptr()
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC537.p().raw(),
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
                c"V8.SnapshotCompress".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.SnapshotCompress".p(),
                h,
            );
        }
        // Have these separate from snapshot_in for compression, since we need to
        // access the compressed data as well as the uncompressed reservations.
        let startup_snapshot = startup_snapshot_in;
        let read_only_snapshot = read_only_snapshot_in;
        let shared_heap_snapshot = shared_heap_snapshot_in;
        let context_snapshots = context_snapshots_in;
        let num_contexts = context_snapshots.size() as u32;
        let read_only_offset = Self::read_only_snapshot_offset(num_contexts as i32);
        let mut total_length = read_only_offset as usize;
        total_length = total_length.wrapping_add(read_only_snapshot.raw_data().length() as usize);
        total_length = total_length.wrapping_add(startup_snapshot.raw_data().length() as usize);
        total_length = total_length.wrapping_add(shared_heap_snapshot.raw_data().length() as usize);
        for context_snapshot in rt::values(context_snapshots.begin().__i, context_snapshots.end().__i) {
            total_length = total_length.wrapping_add(context_snapshot.raw_data().length() as usize);
        }
        let total_length_int = checked_cast_i32_usize(total_length);
        let data = rt::operator_new_array(rt::array_size::<i8>(total_length_int as usize, 0)).cast::<i8>();
        // Zero out pre-payload data. Part of that is only used for padding.
        rt::memset(data.cast::<rt::c_void>(), 0i32, read_only_offset as usize);
        Self::set_header_value(data, Self::NUMBER_OF_CONTEXTS_OFFSET, num_contexts);
        Self::set_header_value(data, Self::REHASHABILITY_OFFSET, if can_be_rehashed { 1i32 } else { 0i32 } as u32);
        // Write version string into snapshot data.
        rt::memset_inline(
            data.offset(Self::VERSION_STRING_OFFSET as isize).cast::<rt::c_void>(),
            0i32,
            Self::VERSION_STRING_LENGTH as usize,
        );
        Version::get_string(Vector::with_data(
            data.offset(Self::VERSION_STRING_OFFSET as isize),
            Self::VERSION_STRING_LENGTH as usize,
        ));
        let mut payload_offset = read_only_offset;
        // Read-only snapshot first, so it's close to the start of the blob.
        // When the blob is page-aligned in the executable, this allows the
        // RO space image within it to also be page-aligned.
        let mut payload_length = read_only_snapshot.raw_data().length() as u32;
        copy_bytes(
            data.offset(payload_offset as isize),
            read_only_snapshot.raw_data().begin().cast(),
            payload_length as usize,
        );
        Self::set_header_value(
            data,
            Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET,
            checksum(vector_of_with_size(data.offset(payload_offset as isize).cast(), payload_length as usize)),
        );
        if V8_FLAGS.serialization_statistics.to_value() {
            // These prints must match the regexp in test/memory/Memory.json
            printf(c"Snapshot blob consists of:\n".p(), rt::va!());
            printf(c"%10d bytes for read-only\n".p(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Startup snapshot (isolate-specific data).
        Self::set_header_value(data, Self::STARTUP_OFFSET_OFFSET, payload_offset);
        payload_length = startup_snapshot.raw_data().length() as u32;
        copy_bytes(
            data.offset(payload_offset as isize),
            startup_snapshot.raw_data().begin().cast(),
            payload_length as usize,
        );
        if V8_FLAGS.serialization_statistics.to_value() {
            printf(c"%10d bytes for startup\n".p(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Shared heap.
        Self::set_header_value(data, Self::SHARED_HEAP_OFFSET_OFFSET, payload_offset);
        payload_length = shared_heap_snapshot.raw_data().length() as u32;
        copy_bytes(
            data.offset(payload_offset as isize),
            shared_heap_snapshot.raw_data().begin().cast(),
            payload_length as usize,
        );
        if V8_FLAGS.serialization_statistics.to_value() {
            // These prints must match the regexp in test/memory/Memory.json
            printf(c"%10d bytes for shared heap\n".p(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Context snapshots (context-specific data).
        for i in 0..num_contexts {
            Self::set_header_value(data, Self::context_snapshot_offset_offset(i as i32), payload_offset);
            let context_snapshot = *context_snapshots.index(i as usize);
            payload_length = context_snapshot.raw_data().length() as u32;
            copy_bytes(
                data.offset(payload_offset as isize),
                context_snapshot.raw_data().begin().cast(),
                payload_length as usize,
            );
            if V8_FLAGS.serialization_statistics.to_value() {
                // These prints must match the regexp in test/memory/Memory.json
                printf(c"%10d bytes for context #%d\n".p(), rt::va!(payload_length, i));
            }
            payload_offset = payload_offset.wrapping_add(payload_length);
        }
        if V8_FLAGS.serialization_statistics.to_value() {
            printf(c"\n".p(), rt::va!());
        }
        let mut result = StartupData { data, raw_size: total_length_int };
        Self::set_header_value(data, Self::CHECKSUM_OFFSET, checksum(Self::checksummed_content(result.p())));
        result
    }
}
