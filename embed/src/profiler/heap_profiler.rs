// Copyright 2009-2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/heap-profiler.cc, src/profiler/heap-profiler.h
// What libv8.so has in another form than src/profiler/heap_profiler.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;
use crate::include::v8_profiler::QueryObjectPredicateVtable;
use crate::lib::utility::{PairFn, make_pair_fn};

impl HeapProfiler {
    pub unsafe fn add_build_embedder_graph_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.build_embedder_graph_callbacks.push_back_move(PairFn::<
            Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        >::with_u1(callback, data));
    }

    pub unsafe fn remove_build_embedder_graph_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let it = find_ptr_wrap_iter_3(
            self.build_embedder_graph_callbacks.begin_mut(),
            self.build_embedder_graph_callbacks.end_mut(),
            Ptr::to(&mut make_pair_fn::<Isolate, *mut EmbedderGraph, *mut rt::c_void, ()>(callback, data)),
        );
        if !eq_wrap_iter(it, self.build_embedder_graph_callbacks.end_mut()) {
            self.build_embedder_graph_callbacks.erase_pair(__wrap_iter::from_ptr(it));
        }
    }

    pub unsafe fn set_get_detachedness_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8>,
        data: Ptr<rt::c_void>,
    ) {
        self.get_detachedness_callback.assign_move(Ptr::to(&mut PairFn_2::with_u1(callback, data)));
    }

    /// Implementation of --heap-snapshot-on-oom.
    /// Precondition: only call this if you have just completed a full GC cycle.
    pub unsafe fn write_snapshot_to_disk_after_gc(&self, options: HeapSnapshotOptions) {
        // We need to set a stack marker for the stack walk performed by the
        // snapshot generator to work.
        self.heap().stack_mut().set_marker_if_needed_and_callback(rt::function_ref!(move || {
            let object = V8::get_current_platform();
            let time: isize = ((*object.cast::<Ptr<PlatformVtable>>()).current_clock_time_milliseconds)(object.raw());
            let pid = OS::get_current_process_id();
            let mut filename = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_isize(t.p().raw(), time);
                rt::object!(string, t_4 = add_str(c"v8-heap-".p(), t.live()));
                rt::object!(string, t_3 = add_string(t_4, c"-".p()));
                rt::temp!(t_5, string);
                rt::object!(string, t_2 = add_string_string(t_3, {
                    to_string(t_5.p().raw(), pid);
                    t_5.live()
                }));
                add_string(filename.p(), t_2, c".heapsnapshot".p());
            }
            let _filename = rt::guard(filename.p());
            if !V8_FLAGS.heap_snapshot_path.value().is_null() {
                filename.assign_str_2(V8_FLAGS.heap_snapshot_path.value());
            }
            let p = rt::operator_new(size_of::<HeapSnapshot>()).cast::<HeapSnapshot>();
            p.construct(self.p());
            rt::scoped!(unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>, result = unique_ptr::<HeapSnapshot, default_delete<HeapSnapshot>>::with_ptr(p));
            rt::object!(generator = HeapSnapshotGenerator::construct(result.get(), options.control, options.context_name_resolver, self.heap(), options.stack_state));
            if !generator.generate_snapshot_after_gc() {
                return;
            }
            rt::object!(stream = FileOutputStream::construct(filename.c_str()));
            if stream.is_open() {
                rt::object!(serializer = HeapSnapshotJSONSerializer::construct(result.get()));
                serializer.serialize(stream.cast());
                printf(c"Wrote heap snapshot to %s.\n".p(), rt::va!(filename.c_str()));
            } else {
                printf(c"Failed to open heap snapshot file '%s' for writing.\n".p(), rt::va!(filename.c_str()));
            }
        }));
        self.ids.remove_dead_entries();
    }

    pub unsafe fn start_sampling_heap_profiler(
        &self,
        sample_interval: usize,
        stack_depth: i32,
        flags: SamplingFlags,
        sample_context_extractor: Option<unsafe extern "C" fn(*mut Isolate) -> *mut rt::c_void>,
    ) -> bool {
        if self.sampling_heap_profiler.to_bool() {
            return false;
        }
        self.sampling_heap_profiler.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<SamplingHeapProfiler>()).cast::<SamplingHeapProfiler>();
            p.construct(self.heap(), self.names.get(), sample_interval, stack_depth, flags, sample_context_extractor);
            p
        });
        true
    }
}

impl HeapProfiler {
    pub unsafe fn query_objects(
        &self,
        context: DirectHandle<Context>,
        predicate: Ptr<QueryObjectPredicate>,
        objects: Ptr<VectorObjectGlobal>,
    ) {
        // We need a stack marker here to allow deterministic passes over the stack.
        // The garbage collection and the two object heap iterators should scan the
        // same part of the stack.
        self.heap().stack_mut().set_marker_if_needed_and_callback(rt::function_ref!(move || {
            {
                let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
                rt::scoped!(VectorJSTypedArray, on_heap_typed_arrays = VectorJSTypedArray::new());
                rt::object!(
                    heap_iterator =
                        CombinedHeapObjectIterator::construct(self.heap(), HeapObjectsFiltering::FilterUnreachable)
                );
                let mut heap_obj = heap_iterator.next();
                while !heap_obj.is_null() {
                    'next: {
                        if is_inaccessible(heap_obj) {
                            break 'next;
                        }
                        if is_feedback_vector_heap_object(heap_obj) {
                            cast::<FeedbackVector, HeapObject, _, Tagged<FeedbackVector>>(heap_obj)
                                .clear_slots(self.isolate());
                        } else if is_js_typed_array_heap_object(heap_obj)
                            && cast::<JSTypedArray, HeapObject, _, Tagged<JSTypedArray>>(heap_obj).is_on_heap()
                        {
                            // Cannot call typed_array->get_buffer() here directly because it may
                            // trigger GC. Defer that call by collecting the object in a vector.
                            on_heap_typed_arrays.push_back_move(handle::<_, Handle_2<JSTypedArray>>(
                                cast::<JSTypedArray, HeapObject, _, Tagged<JSTypedArray>>(heap_obj),
                                self.isolate(),
                            ));
                        }
                    }
                    heap_obj = heap_iterator.next();
                }
                for typed_array in rt::each(on_heap_typed_arrays.begin_mut().__i, on_heap_typed_arrays.end_mut().__i) {
                    // Convert the on-heap typed array into off-heap typed array, so that
                    // its ArrayBuffer becomes valid and can be returned in the result.
                    typed_array.get_buffer(self.isolate());
                }
            }
            // We should return accurate information about live objects, so we need to
            // collect all garbage first.
            self.heap().collect_all_available_garbage(GarbageCollectionReason::HeapProfiler);
            rt::object!(
                heap_iterator =
                    CombinedHeapObjectIterator::construct(self.heap(), HeapObjectsFiltering::FilterUnreachable)
            );
            let mut heap_obj = heap_iterator.next();
            while !heap_obj.is_null() {
                'next: {
                    if is_inaccessible(heap_obj) {
                        break 'next;
                    }
                    if !is_js_object_heap_object(heap_obj) || is_js_external_object_heap_object(heap_obj) {
                        break 'next;
                    }
                    let mut v8_obj = Utils::to_local_js_object(direct_handle_tagged(
                        cast::<JSObject, HeapObject, _, Tagged<JSObject>>(heap_obj),
                        self.isolate(),
                    ));
                    if !((*predicate.cast::<Ptr<QueryObjectPredicateVtable>>()).filter)(
                        predicate.raw(),
                        rt::same_bytes(v8_obj),
                    ) {
                        break 'next;
                    }
                    objects.emplace_back_with_2_args_2(Ptr::to(&mut self.isolate().cast()), v8_obj.p());
                }
                heap_obj = heap_iterator.next();
            }
        }));
    }
}
