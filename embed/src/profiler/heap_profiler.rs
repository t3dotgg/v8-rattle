// Copyright 2009-2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/heap-profiler.cc, src/profiler/heap-profiler.h
// What libv8.so has in another form than src/profiler/heap_profiler.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;
use crate::include::v8_profiler::QueryObjectPredicateVtable;
use crate::lib::memory::ConstructWithHeap_2;
use crate::lib::utility::{PairFn_3, make_pair_fn};

rt::forward!(HeapProfiler as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl HeapProfiler {
    pub unsafe fn add_build_embedder_graph_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        VectorFn_2::push_back_move(&raw mut (*this).build_embedder_graph_callbacks, PairFn_3::<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>::with_u1(callback, data));
    }

    pub unsafe fn remove_build_embedder_graph_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let it = find_wrap_iter_3::<
            *mut PairFn_3<
                Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
                *mut rt::c_void,
            >,
            PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
        >(
            VectorFn_2::begin_mut(&raw mut (*this).build_embedder_graph_callbacks),
            VectorFn_2::end_mut(&raw mut (*this).build_embedder_graph_callbacks),
            &make_pair_fn::<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>(callback, data),
        );
        if !eq_wrap_iter::<
            PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
        >(it, VectorFn_2::end_mut(&raw mut (*this).build_embedder_graph_callbacks))
        {
            VectorFn_2::erase_pair(&raw mut (*this).build_embedder_graph_callbacks, WrapIterFn::from_ptr(it));
        }
    }

    pub unsafe fn set_get_detachedness_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8>,
        data: *mut rt::c_void,
    ) {
        PairFn_2::assign_move(&raw mut (*this).get_detachedness_callback, &mut PairFn_2::with_u1(callback, data));
    }
}

impl WriteSnapshotToDiskAfterGCClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let object = V8::get_current_platform();
        let time: isize = ((**(object as *const *const PlatformVtable)).current_clock_time_milliseconds)(object);
        let pid = OS::get_current_process_id();
        let mut filename = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_5, string);
            rt::temp!(t_2, string);
            add(
                t_2.p(),
                {
                    add_str_string(
                        t_3.p(),
                        {
                            add_str(t_4.p(), c"v8-heap-".as_ptr(), {
                                to_string_isize(t.p(), time);
                                t.live()
                            });
                            t_4.live()
                        },
                        c"-".as_ptr(),
                    );
                    t_3.live()
                },
                {
                    to_string(t_5.p(), pid);
                    t_5.live()
                },
            );
            add_str_string(&raw mut filename, t_2.live(), c".heapsnapshot".as_ptr());
        }
        let _filename = rt::guard(&raw mut filename);
        if !V8_FLAGS.heap_snapshot_path.value().is_null() {
            string::assign_str_2(&raw mut filename, V8_FLAGS.heap_snapshot_path.value());
        }
        let p = rt::operator_new(size_of::<HeapSnapshot>()) as *mut HeapSnapshot;
        HeapSnapshot::construct(p, (*this).this_);
        rt::scoped!(unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>, result = unique_ptr::<HeapSnapshot, default_delete<HeapSnapshot>>::with_p(p));
        rt::object!(
            generator = HeapSnapshotGenerator::construct(
                result.get(),
                (*this).options.control,
                (*this).options.context_name_resolver,
                HeapProfiler::heap((*this).this_),
                (*this).options.stack_state
            )
        );
        if !HeapSnapshotGenerator::generate_snapshot_after_gc(generator) {
            return;
        }
        rt::object!(stream = FileOutputStream::construct(string::c_str(&raw const filename)));
        if FileOutputStream::is_open(stream) {
            rt::object!(serializer = HeapSnapshotJSONSerializer::construct(result.get()));
            HeapSnapshotJSONSerializer::serialize(serializer, stream as *mut OutputStream);
            print_f(c"Wrote heap snapshot to %s.\n".as_ptr(), rt::va!(string::c_str(&raw const filename)));
        } else {
            print_f(
                c"Failed to open heap snapshot file '%s' for writing.\n".as_ptr(),
                rt::va!(string::c_str(&raw const filename)),
            );
        }
    }
}

impl HeapProfiler {
    pub unsafe fn start_sampling_heap_profiler(
        this: *mut Self,
        sample_interval: usize,
        stack_depth: i32,
        flags: SamplingFlags,
        sample_context_extractor: Option<unsafe extern "C" fn(*mut Isolate) -> *mut rt::c_void>,
    ) -> bool {
        if (*this).sampling_heap_profiler.to_bool() {
            return false;
        }
        let p = rt::operator_new(size_of::<SamplingHeapProfiler>()) as *mut SamplingHeapProfiler;
        SamplingHeapProfiler::construct(
            p,
            Self::heap(this),
            (*this).names.get(),
            sample_interval,
            stack_depth,
            flags,
            sample_context_extractor,
        );
        unique_ptr::<SamplingHeapProfiler, default_delete<SamplingHeapProfiler>>::reset::<()>(
            &raw mut (*this).sampling_heap_profiler,
            p,
        );
        true
    }
}

impl QueryObjectsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let _handle_scope = rt::scoped(HandleScope::new(HeapProfiler::isolate((*this).this_)));
            rt::scoped!(VectorJSTypedArray, on_heap_typed_arrays = VectorJSTypedArray::new());
            rt::object!(
                heap_iterator = CombinedHeapObjectIterator::construct(
                    HeapProfiler::heap((*this).this_),
                    HeapObjectsFiltering::FilterUnreachable
                )
            );
            let mut heap_obj = CombinedHeapObjectIterator::next(heap_iterator);
            while !heap_obj.is_null() {
                'next: {
                    if is_inaccessible(heap_obj) {
                        break 'next;
                    }
                    if is_feedback_vector_heap_object(heap_obj) {
                        FeedbackVector::clear_slots(
                            cast::<TaggedHeapObject, Tagged<FeedbackVector>, FeedbackVector, HeapObject>(heap_obj)
                                .arrow(),
                            HeapProfiler::isolate((*this).this_),
                        );
                    } else if is_js_typed_array_heap_object(heap_obj)
                        && JSTypedArray::is_on_heap(
                            cast::<TaggedHeapObject, Tagged<JSTypedArray>, JSTypedArray, HeapObject>(heap_obj).arrow(),
                        )
                    {
                        // Cannot call typed_array->get_buffer() here directly because it may
                        // trigger GC. Defer that call by collecting the object in a vector.
                        VectorJSTypedArray::push_back_move(
                            &raw mut on_heap_typed_arrays,
                            handle::<Tagged<JSTypedArray>, JSTypedArray>(
                                cast::<TaggedHeapObject, Tagged<JSTypedArray>, JSTypedArray, HeapObject>(heap_obj),
                                HeapProfiler::isolate((*this).this_),
                            ),
                        );
                    }
                }
                heap_obj = CombinedHeapObjectIterator::next(heap_iterator);
            }
            for typed_array in rt::each(
                VectorJSTypedArray::begin_mut(&raw mut on_heap_typed_arrays).__i,
                VectorJSTypedArray::end_mut(&raw mut on_heap_typed_arrays).__i,
            ) {
                // Convert the on-heap typed array into off-heap typed array, so that
                // its ArrayBuffer becomes valid and can be returned in the result.
                JSTypedArray::get_buffer((*typed_array).arrow().arrow(), HeapProfiler::isolate((*this).this_));
            }
        }
        // We should return accurate information about live objects, so we need to
        // collect all garbage first.
        Heap::collect_all_available_garbage(HeapProfiler::heap((*this).this_), GarbageCollectionReason::HeapProfiler);
        rt::object!(
            heap_iterator = CombinedHeapObjectIterator::construct(
                HeapProfiler::heap((*this).this_),
                HeapObjectsFiltering::FilterUnreachable
            )
        );
        let mut heap_obj = CombinedHeapObjectIterator::next(heap_iterator);
        while !heap_obj.is_null() {
            'next: {
                if is_inaccessible(heap_obj) {
                    break 'next;
                }
                if !is_js_object_heap_object(heap_obj) || is_js_external_object_heap_object(heap_obj) {
                    break 'next;
                }
                let mut v8_obj = Utils::to_local_js_object(direct_handle_tagged::<Tagged<JSObject>, JSObject>(
                    cast::<TaggedHeapObject, Tagged<JSObject>, JSObject, HeapObject>(heap_obj),
                    HeapProfiler::isolate((*this).this_),
                ));
                if !((**((*this).predicate as *const *const QueryObjectPredicateVtable)).filter)(
                    (*this).predicate,
                    rt::same_bytes(v8_obj),
                ) {
                    break 'next;
                }
                VectorObjectGlobal::emplace_back_7::<
                    *mut Isolate,
                    Local<v8_object::Object>,
                    Isolate,
                    *mut Local<v8_object::Object>,
                >(
                    (*this).objects, &mut (HeapProfiler::isolate((*this).this_) as *mut Isolate), &raw mut v8_obj
                );
            }
            heap_obj = CombinedHeapObjectIterator::next(heap_iterator);
        }
    }
}
