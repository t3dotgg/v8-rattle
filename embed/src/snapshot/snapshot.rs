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
        isolate: *mut Isolate,
        contexts: *mut VectorContextTagged,
        embedder_fields_serializers: *const vector<
            SerializeEmbedderFieldsCallback,
            allocator<SerializeEmbedderFieldsCallback>,
        >,
        safepoint_scope: *const SafepointScope,
        no_gc: *const DisallowGarbageCollection,
        mut flags: Flags<u32, u32, u32>,
    ) -> StartupData {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC412.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"v8".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC412.p(),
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
                c"V8.SnapshotCreate".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"V8.SnapshotCreate".as_ptr(),
                h,
            );
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        Flags::<u32, u32, u32>::bitor_assign(&raw mut flags, Self::ALLOW_SERIALIZING_ALL_TRUSTED_OBJECTS);
        let num_contexts = VectorContextTagged::size(contexts) as i32;
        let profile = V8_FLAGS.profile_deserialization.to_bool();
        let mut timer = ElapsedTimer::new();
        let mut ro_ms: f64 = 0.0;
        let mut startup_ms: f64 = 0.0;
        let mut shared_heap_ms: f64 = 0.0;
        rt::scoped!(vector<f64, allocator<f64>>, context_ms = vector::<f64, allocator<f64>>::with_n_and_x(num_contexts as usize, &0.0));
        if profile {
            ElapsedTimer::start(&raw mut timer);
        }
        rt::object!(read_only_serializer = ReadOnlySerializer::construct(isolate, flags));
        ReadOnlySerializer::serialize(read_only_serializer);
        if profile {
            ro_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
        }
        // TODO(v8:6593): generalize rehashing, and remove this flag.
        let mut can_be_rehashed = RootsSerializer::can_be_rehashed(read_only_serializer as *const RootsSerializer);
        rt::object!(shared_heap_serializer = SharedHeapSerializer::construct(isolate, flags));
        if profile {
            ElapsedTimer::restart(&raw mut timer);
        }
        rt::object!(startup_serializer = StartupSerializer::construct(isolate, flags, shared_heap_serializer));
        StartupSerializer::serialize_strong_references(startup_serializer, no_gc);
        if profile {
            startup_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
        }
        // Serialize each context with a new serializer.
        rt::scoped!(
            vector<*mut SnapshotData, allocator<*mut SnapshotData>>,
            context_snapshots = vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::new()
        );
        vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::reserve(
            &raw mut context_snapshots,
            num_contexts as usize,
        );
        rt::scoped!(vector<i32, allocator<i32>>, context_allocation_sizes = vector::<i32, allocator<i32>>::new());
        for i in 0..num_contexts {
            if profile {
                ElapsedTimer::restart(&raw mut timer);
            }
            rt::object!(
                context_serializer = ContextSerializer::construct(
                    isolate,
                    flags,
                    startup_serializer,
                    *vector::<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>::index(
                        embedder_fields_serializers,
                        i as usize
                    )
                )
            );
            ContextSerializer::serialize(context_serializer, VectorContextTagged::at_mut(contexts, i as usize), no_gc);
            can_be_rehashed = can_be_rehashed && ContextSerializer::can_be_rehashed(context_serializer);
            let p = rt::operator_new(size_of::<SnapshotData>()) as *mut SnapshotData;
            SnapshotData::construct(p, context_serializer as *const Serializer);
            vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::push_back_move(&raw mut context_snapshots, p);
            if profile {
                *vector::<f64, allocator<f64>>::index_mut(&raw mut context_ms, i as usize) =
                    TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            }
            if V8_FLAGS.serialization_statistics.to_bool() {
                vector::<i32, allocator<i32>>::push_back_move(
                    &raw mut context_allocation_sizes,
                    Serializer::total_allocation_size(context_serializer as *const Serializer),
                );
            }
        }
        if profile {
            ElapsedTimer::restart(&raw mut timer);
        }
        StartupSerializer::serialize_weak_references_and_deferred(startup_serializer);
        can_be_rehashed =
            can_be_rehashed && RootsSerializer::can_be_rehashed(startup_serializer as *const RootsSerializer);
        StartupSerializer::check_no_dirty_finalization_registries(startup_serializer);
        if profile {
            startup_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            ElapsedTimer::restart(&raw mut timer);
        }
        SharedHeapSerializer::finalize_serialization(shared_heap_serializer);
        can_be_rehashed =
            can_be_rehashed && RootsSerializer::can_be_rehashed(shared_heap_serializer as *const RootsSerializer);
        if profile {
            shared_heap_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
        }
        if V8_FLAGS.serialization_statistics.to_bool() {
            // The shared heap snapshot can be empty, no problem.
            // DCHECK_NE(shared_heap_serializer.total_allocation_size(), 0);
            let mut per_isolate_allocation_size =
                Serializer::total_allocation_size(startup_serializer as *const Serializer);
            let per_process_allocation_size =
                Serializer::total_allocation_size(read_only_serializer as *const Serializer);
            // TODO(jgruber): At snapshot-generation time we don't know whether the
            // shared heap snapshot will actually be shared at runtime, or if it will
            // be deserialized into each isolate. Conservatively account to per-isolate
            // memory here.
            per_isolate_allocation_size = per_isolate_allocation_size
                .wrapping_add(Serializer::total_allocation_size(shared_heap_serializer as *const Serializer));
            // These prints must match the regexp in test/memory/Memory.json
            print_f(c"Deserialization will allocate:\n".as_ptr(), rt::va!());
            print_f(c"%10d bytes per process\n".as_ptr(), rt::va!(per_process_allocation_size));
            print_f(c"%10d bytes per isolate\n".as_ptr(), rt::va!(per_isolate_allocation_size));
            for i in 0..num_contexts {
                print_f(
                    c"%10d bytes per context #%d\n".as_ptr(),
                    rt::va!(
                        *vector::<i32, allocator<i32>>::index_mut(&raw mut context_allocation_sizes, i as usize),
                        i
                    ),
                );
            }
            print_f(c"\n".as_ptr(), rt::va!());
        }
        if profile {
            ElapsedTimer::restart(&raw mut timer);
        }
        rt::object!(read_only_snapshot = SnapshotData::construct(read_only_serializer as *const Serializer));
        if profile {
            ro_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            ElapsedTimer::restart(&raw mut timer);
        }
        rt::object!(shared_heap_snapshot = SnapshotData::construct(shared_heap_serializer as *const Serializer));
        if profile {
            shared_heap_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            ElapsedTimer::restart(&raw mut timer);
        }
        rt::object!(startup_snapshot = SnapshotData::construct(startup_serializer as *const Serializer));
        if profile {
            startup_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            print_f(
                c"[Serializing read-only space (%d bytes) took %0.3f ms]\n".as_ptr(),
                rt::va!(SnapshotData::raw_data(read_only_snapshot).length(), ro_ms),
            );
            print_f(
                c"[Serializing isolate (%d bytes) took %0.3f ms]\n".as_ptr(),
                rt::va!(SnapshotData::raw_data(startup_snapshot).length(), startup_ms),
            );
            print_f(
                c"[Serializing shared heap (%d bytes) took %0.3f ms]\n".as_ptr(),
                rt::va!(SnapshotData::raw_data(shared_heap_snapshot).length(), shared_heap_ms),
            );
            for i in 0..num_contexts {
                print_f(
                    c"[Serializing context #%d (%d bytes) took %0.3f ms]\n".as_ptr(),
                    rt::va!(
                        i,
                        SnapshotData::raw_data(*vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::index_mut(
                            &raw mut context_snapshots,
                            i as usize
                        ))
                        .length(),
                        *vector::<f64, allocator<f64>>::index_mut(&raw mut context_ms, i as usize)
                    ),
                );
            }
        }
        let result = SnapshotImpl::create_snapshot_blob(
            startup_snapshot,
            read_only_snapshot,
            shared_heap_snapshot,
            &raw const context_snapshots,
            can_be_rehashed,
        );
        let mut begin =
            vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::begin_mut(&raw mut context_snapshots);
        let end = vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::end_mut(&raw mut context_snapshots);
        while !eq_wrap_iter::<*mut SnapshotData>(begin, end) {
            let ptr = *begin.deref() as *const SnapshotData;
            if !(ptr as *mut SnapshotData).is_null() {
                SnapshotData::delete(ptr as *mut SnapshotData);
            }
            __wrap_iter::<*mut *mut SnapshotData>::inc(&raw mut begin);
        }
        check!(Self::verify_checksum(&raw const result), c"Snapshot::VerifyChecksum(&result)");
        result
    }
}

impl SnapshotImpl {
    pub unsafe fn create_snapshot_blob(
        startup_snapshot_in: *const SnapshotData,
        read_only_snapshot_in: *const SnapshotData,
        shared_heap_snapshot_in: *const SnapshotData,
        context_snapshots_in: *const vector<*mut SnapshotData, allocator<*mut SnapshotData>>,
        can_be_rehashed: bool,
    ) -> StartupData {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC538.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"v8".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC538.p(),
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
                c"V8.SnapshotCompress".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"V8.SnapshotCompress".as_ptr(),
                h,
            );
        }
        // Have these separate from snapshot_in for compression, since we need to
        // access the compressed data as well as the uncompressed reservations.
        let startup_snapshot = startup_snapshot_in;
        let read_only_snapshot = read_only_snapshot_in;
        let shared_heap_snapshot = shared_heap_snapshot_in;
        let context_snapshots = context_snapshots_in;
        let num_contexts = vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::size(context_snapshots) as u32;
        let read_only_offset = Self::read_only_snapshot_offset(num_contexts as i32);
        let mut total_length = read_only_offset as usize;
        total_length = total_length.wrapping_add(SnapshotData::raw_data(read_only_snapshot).length() as usize);
        total_length = total_length.wrapping_add(SnapshotData::raw_data(startup_snapshot).length() as usize);
        total_length = total_length.wrapping_add(SnapshotData::raw_data(shared_heap_snapshot).length() as usize);
        for context_snapshot in rt::values(
            vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::begin(context_snapshots).__i,
            vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::end(context_snapshots).__i,
        ) {
            total_length = total_length.wrapping_add(SnapshotData::raw_data(context_snapshot).length() as usize);
        }
        let total_length_int = checked_cast_i32_usize(total_length);
        let data = rt::operator_new_array(rt::array_size::<i8>(total_length_int as usize, 0)) as *mut i8;
        // Zero out pre-payload data. Part of that is only used for padding.
        rt::memset(data as *mut rt::c_void, 0i32, read_only_offset as usize);
        Self::set_header_value(data, Self::NUMBER_OF_CONTEXTS_OFFSET, num_contexts);
        Self::set_header_value(data, Self::REHASHABILITY_OFFSET, if can_be_rehashed { 1i32 } else { 0i32 } as u32);
        // Write version string into snapshot data.
        rt::memset_inline(
            data.offset(Self::VERSION_STRING_OFFSET as isize) as *mut rt::c_void,
            0i32,
            Self::VERSION_STRING_LENGTH as usize,
        );
        Version::get_string(Vector::<i8>::with_data(
            data.offset(Self::VERSION_STRING_OFFSET as isize),
            Self::VERSION_STRING_LENGTH as usize,
        ));
        let mut payload_offset = read_only_offset;
        // Read-only snapshot first, so it's close to the start of the blob.
        // When the blob is page-aligned in the executable, this allows the
        // RO space image within it to also be page-aligned.
        let mut payload_length = SnapshotData::raw_data(read_only_snapshot).length() as u32;
        copy_bytes::<i8>(
            data.offset(payload_offset as isize),
            SnapshotData::raw_data(read_only_snapshot).begin() as *const i8,
            payload_length as usize,
        );
        Self::set_header_value(
            data,
            Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET,
            checksum(vector_of_with_size::<*const u8, ConstVector<u8>>(
                data.offset(payload_offset as isize) as *const u8,
                payload_length as usize,
            )),
        );
        if V8_FLAGS.serialization_statistics.to_bool() {
            // These prints must match the regexp in test/memory/Memory.json
            print_f(c"Snapshot blob consists of:\n".as_ptr(), rt::va!());
            print_f(c"%10d bytes for read-only\n".as_ptr(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Startup snapshot (isolate-specific data).
        Self::set_header_value(data, Self::STARTUP_OFFSET_OFFSET, payload_offset);
        payload_length = SnapshotData::raw_data(startup_snapshot).length() as u32;
        copy_bytes::<i8>(
            data.offset(payload_offset as isize),
            SnapshotData::raw_data(startup_snapshot).begin() as *const i8,
            payload_length as usize,
        );
        if V8_FLAGS.serialization_statistics.to_bool() {
            print_f(c"%10d bytes for startup\n".as_ptr(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Shared heap.
        Self::set_header_value(data, Self::SHARED_HEAP_OFFSET_OFFSET, payload_offset);
        payload_length = SnapshotData::raw_data(shared_heap_snapshot).length() as u32;
        copy_bytes::<i8>(
            data.offset(payload_offset as isize),
            SnapshotData::raw_data(shared_heap_snapshot).begin() as *const i8,
            payload_length as usize,
        );
        if V8_FLAGS.serialization_statistics.to_bool() {
            // These prints must match the regexp in test/memory/Memory.json
            print_f(c"%10d bytes for shared heap\n".as_ptr(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Context snapshots (context-specific data).
        for i in 0..num_contexts {
            Self::set_header_value(data, Self::context_snapshot_offset_offset(i as i32), payload_offset);
            let context_snapshot =
                *vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::index(context_snapshots, i as usize);
            payload_length = SnapshotData::raw_data(context_snapshot).length() as u32;
            copy_bytes::<i8>(
                data.offset(payload_offset as isize),
                SnapshotData::raw_data(context_snapshot).begin() as *const i8,
                payload_length as usize,
            );
            if V8_FLAGS.serialization_statistics.to_bool() {
                // These prints must match the regexp in test/memory/Memory.json
                print_f(c"%10d bytes for context #%d\n".as_ptr(), rt::va!(payload_length, i));
            }
            payload_offset = payload_offset.wrapping_add(payload_length);
        }
        if V8_FLAGS.serialization_statistics.to_bool() {
            print_f(c"\n".as_ptr(), rt::va!());
        }
        let result = StartupData { data: data, raw_size: total_length_int };
        Self::set_header_value(data, Self::CHECKSUM_OFFSET, checksum(Self::checksummed_content(&raw const result)));
        result
    }
}

impl SnapshotCreatorImpl {
    pub unsafe fn destroy(this: *mut Self) {
        if ReadOnlySpace::writable(Heap::read_only_space(Isolate::heap_mut((*this).isolate))) {
            // Finalize the RO heap in order to leave the Isolate in a consistent state.
            ReadOnlyHeap::on_create_heap_objects_complete(Isolate::read_only_heap((*this).isolate), (*this).isolate);
        }
        // Destroy leftover global handles (i.e. if create_blob was never called).
        let mut i: usize = 0;
        while i < vector::<SerializableContext, allocator<SerializableContext>>::size(&raw const (*this).contexts) {
            GlobalHandles::destroy_with_location(
                (*vector::<SerializableContext, allocator<SerializableContext>>::index_mut(
                    &raw mut (*this).contexts,
                    i,
                ))
                .handle_location,
            );
            (*vector::<SerializableContext, allocator<SerializableContext>>::index_mut(&raw mut (*this).contexts, i))
                .handle_location = std::ptr::null_mut::<usize>();
            i += 1;
        }
        Isolate::exit((*this).isolate);
        if (*this).owns_isolate {
            Isolate::delete((*this).isolate);
        }
        vector::<SerializableContext, allocator<SerializableContext>>::destroy(&raw mut (*this).contexts);
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::destroy_array_buffer_allocator(
            &raw mut (*this).array_buffer_allocator,
        );
    }
}
