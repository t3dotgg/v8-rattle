// Copyright 2009-2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/heap-profiler.cc, src/profiler/heap-profiler.h

use crate::include::v8_profiler;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_profiler::{
    AllocationProfile, AllocationProfileSample, EmbedderGraph, HeapSnapshotMode, HeapSnapshotOptions, NodeDetachedness,
    NumericsMode, OutputStream, QueryObjectPredicate, SamplingFlags,
};
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::include::v8_value::Value;
use crate::lib::algorithm::{find_if, find_ptr_wrap_iter_3};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::{add_str, add_string, add_string_string, string};
use crate::lib::utility::PairFn_2;
use crate::lib::vector::{VectorFn_2, VectorHeapSnapshot, VectorJSTypedArray, VectorObjectGlobal, VectorValueLocal, vector};
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::common::globals::GarbageCollectionReason;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, handle};
use crate::src::heap::combined_heap::CombinedHeapObjectIterator;
use crate::src::heap::cppgc_js::cpp_heap::MoveListenerImpl;
use crate::src::heap::heap::{
    CppClassNamesAsHeapObjectNameScope, Heap, HeapObjectAllocationTracker, HeapObjectIterator, HeapObjectsFiltering,
};
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::init::v8::V8;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::{
    HeapObject, is_feedback_vector_heap_object, is_js_api_wrapper_object, is_js_external_object_heap_object,
    is_js_object_heap_object, is_js_typed_array_heap_object,
};
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_inaccessible;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::profiler::allocation_tracker::AllocationTracker;
use crate::src::profiler::heap_snapshot_generator::{
    HeapObjectsMap, HeapSnapshot, HeapSnapshotGenerator, HeapSnapshotJSONSerializer,
};
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfiler;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::output_stream::{FileOutputStream, StringOutputStream};
use crate::src::utils::utils::printf;
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::WrapIterFn;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{make_pair, pair};
#[cfg(feature = "dchecks")]
use crate::{src::objects::oddball_predicates::is_wasm_null_heap_object};

/// A class which can notify the corresponding HeapProfiler when the embedder
/// heap moves its objects to different locations, so that heap snapshots can
/// generate consistent IDs for moved objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfilerNativeMoveListener {
    pub vptr: Ptr<rt::Table>,
    pub profiler: Ptr<HeapProfiler>,
}

impl HeapProfilerNativeMoveListener {
    #[inline]
    pub unsafe fn new(profiler: Ptr<HeapProfiler>) -> Self {
        Self { vptr: Ptr::new(rt::table!(HEAP_PROFILER_NATIVE_MOVE_LISTENER_VTABLE)), profiler }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<HeapProfilerNativeMoveListenerVtable>>()).delete)(self.p().raw())
    }

    /// The subclass's destructor implementation should stop listening.
    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfilerNativeMoveListenerVtable {
    pub destroy: unsafe fn(*mut HeapProfilerNativeMoveListener),
    pub delete: unsafe fn(*mut HeapProfilerNativeMoveListener),
    pub start_listening: unsafe fn(*mut HeapProfilerNativeMoveListener),
    pub stop_listening: unsafe fn(*mut HeapProfilerNativeMoveListener),
}

pub static HEAP_PROFILER_NATIVE_MOVE_LISTENER_VTABLE: rt::Const<(rt::VTable<HeapProfilerNativeMoveListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapProfilerNativeMoveListenerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            start_listening: |p0| rt::pure_virtual(),
            stop_listening: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfiler {
    pub base: HeapObjectAllocationTracker,
    /// Mapping from HeapObject addresses to objects' uids.
    pub ids: unique_ptr<HeapObjectsMap, default_delete<HeapObjectsMap>>,
    pub snapshots: VectorHeapSnapshot,
    pub names: unique_ptr<StringsStorage, default_delete<StringsStorage>>,
    pub allocation_tracker: unique_ptr<AllocationTracker, default_delete<AllocationTracker>>,
    pub is_tracking_object_moves: bool,
    pub is_taking_snapshot: bool,
    pub profiler_mutex: Mutex,
    pub sampling_heap_profiler: unique_ptr<SamplingHeapProfiler, default_delete<SamplingHeapProfiler>>,
    pub build_embedder_graph_callbacks: VectorFn_2,
    pub get_detachedness_callback: PairFn_2,
    pub native_move_listener:
        unique_ptr<HeapProfilerNativeMoveListener, default_delete<HeapProfilerNativeMoveListener>>,
}

rt::derives!(HeapProfiler, base: HeapObjectAllocationTracker);

impl HeapProfiler {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<HeapProfilerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn is_sampling_allocations(&self) -> bool { self.sampling_heap_profiler.to_bool() }

    #[inline]
    pub unsafe fn allocation_tracker(&self) -> Ptr<AllocationTracker> { self.allocation_tracker.get() }

    #[inline]
    pub unsafe fn heap_object_map(&self) -> Ptr<HeapObjectsMap> { self.ids.get() }

    #[inline]
    pub unsafe fn names(&self) -> Ptr<StringsStorage> { self.names.get() }

    #[inline]
    pub unsafe fn has_build_embedder_graph_callback(&self) -> bool { !self.build_embedder_graph_callbacks.empty() }

    #[inline]
    pub unsafe fn has_get_detachedness_callback(&self) -> bool { self.get_detachedness_callback.first.is_some() }

    #[inline]
    pub unsafe fn is_tracking_object_moves(&self) -> bool { self.is_tracking_object_moves }

    #[inline]
    pub unsafe fn set_native_move_listener(
        &self,
        mut listener: unique_ptr<HeapProfilerNativeMoveListener, default_delete<HeapProfilerNativeMoveListener>>,
    ) {
        let _listener = rt::guard(listener.p());
        self.native_move_listener.assign_move::<(), (), ()>(listener.p());
        if self.is_tracking_object_moves() && self.native_move_listener.to_bool() {
            self.native_move_listener.arrow().cast::<MoveListenerImpl>().start_listening();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfilerVtable {
    pub allocation_event: unsafe fn(*mut HeapProfiler, usize, i32),
    pub move_event: unsafe fn(*mut HeapProfiler, usize, usize, i32),
    pub update_object_size_event: unsafe fn(*mut HeapProfiler, usize, i32),
    pub destroy: unsafe fn(*mut HeapProfiler),
    pub delete: unsafe fn(*mut HeapProfiler),
}

pub static HEAP_PROFILER_VTABLE: rt::Const<(rt::VTable<HeapProfilerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapProfilerVtable {
        allocation_event: |p0, p1, p2| unsafe { (*p0).allocation_event(p1, p2) },
        move_event: |p0, p1, p2, p3| unsafe { Ptr::new(p0 as *mut HeapObjectAllocationTracker).move_event(p1, p2, p3) },
        update_object_size_event: |p0, p1, p2| unsafe { (*p0).update_object_size_event(p1, p2) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl HeapProfiler {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        *self.p().cast::<HeapObjectAllocationTracker>().m() = HeapObjectAllocationTracker::new();
        self.m().vptr = Ptr::new(rt::table!(HEAP_PROFILER_VTABLE));
        let p = rt::operator_new(size_of::<HeapObjectsMap>()).cast::<HeapObjectsMap>();
        p.construct(heap);
        self.m().ids = unique_ptr::<HeapObjectsMap, default_delete<HeapObjectsMap>>::with_ptr(p);
        self.m().snapshots = VectorHeapSnapshot::new();
        let p_2 = rt::operator_new(size_of::<StringsStorage>()).cast::<StringsStorage>();
        p_2.construct(V8_FLAGS.heap_snapshot_string_limit.value());
        self.m().names = unique_ptr::<StringsStorage, default_delete<StringsStorage>>::with_ptr(p_2);
        self.m().allocation_tracker = unique_ptr::<AllocationTracker, default_delete<AllocationTracker>>::new();
        self.m().is_tracking_object_moves = false;
        self.m().is_taking_snapshot = false;
        self.profiler_mutex.construct();
        self.m().sampling_heap_profiler =
            unique_ptr::<SamplingHeapProfiler, default_delete<SamplingHeapProfiler>>::new();
        self.m().build_embedder_graph_callbacks = VectorFn_2::new();
        self.m().get_detachedness_callback = PairFn_2::new_fn();
        self.m().native_move_listener =
            unique_ptr::<HeapProfilerNativeMoveListener, default_delete<HeapProfilerNativeMoveListener>>::new();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(HEAP_PROFILER_VTABLE));
        self.native_move_listener.destroy::<(), (), (), ()>();
        self.build_embedder_graph_callbacks.destroy();
        self.sampling_heap_profiler.destroy::<(), (), (), ()>();
        self.profiler_mutex.destroy();
        self.allocation_tracker.destroy::<(), (), (), ()>();
        self.names.destroy::<(), (), (), ()>();
        self.snapshots.destroy_2();
        self.ids.destroy::<(), (), (), ()>();
        HeapObjectAllocationTracker::destroy(self);
    }

    pub unsafe fn delete_all_snapshots(&self) {
        self.snapshots.clear_2();
        self.maybe_clear_strings_storage();
    }

    pub unsafe fn maybe_clear_strings_storage(&self) {
        if self.snapshots.empty()
            && !self.sampling_heap_profiler.to_bool()
            && !self.allocation_tracker.to_bool()
            && !self.is_taking_snapshot
        {
            self.names.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<StringsStorage>()).cast::<StringsStorage>();
                p.construct(V8_FLAGS.heap_snapshot_string_limit.value());
                p
            });
        }
    }

    pub unsafe fn remove_snapshot(&self, snapshot: Ptr<HeapSnapshot>) {
        self.snapshots.erase(__wrap_iter::from_ptr(find_if::<
            _,
            unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>,
            _,
        >(
            self.snapshots.begin_mut(),
            self.snapshots.end_mut(),
            move |entry: unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>| entry.get() == snapshot,
        )));
    }

    pub unsafe fn get_detached_js_wrapper_objects(&self, ret: Ptr<VectorValueLocal>) {
        self.heap().collect_all_available_garbage(GarbageCollectionReason::HeapProfiler);
        *ret.m() = VectorValueLocal::new();
        let _js_objects_found = rt::guard(ret);
        rt::object!(iterator = HeapObjectIterator::construct(self.heap(), HeapObjectsFiltering::NoFiltering));
        let mut obj = iterator.next();
        while !obj.is_null() {
            'next: {
                if TrustedHeapLayout::in_code_space(obj) {
                    break 'next;
                }
                if !is_js_api_wrapper_object(obj) {
                    break 'next;
                }
                // Ensure object is wrappable, otherwise get_detachedness() can crash
                let wrapper = CppHeapObjectWrapper::from_js_object(cast::<JSObject, HeapObject, _, _>(obj));
                if wrapper
                    .get_cpp_heap_wrappable(IsolateForPointerCompression::new(self.isolate()), ANY_CPP_HEAP_POINTER)
                    .is_null()
                {
                    break 'next;
                }
                let data = Local::<Value>::from_local_object(Utils::to_local_js_object(direct_handle_tagged(
                    cast::<JSObject, HeapObject, _, Tagged<JSObject>>(obj),
                    self.isolate(),
                )));
                let detachedness = self.get_detachedness(data, 0);
                if !matches!(detachedness, NodeDetachedness::Detached) {
                    break 'next;
                }
                ret.push_back_copy(data);
            }
            obj = iterator.next();
        }
        core::mem::forget(_js_objects_found);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_build_embedder_graph_callback(
        &self,
        callback: Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.build_embedder_graph_callbacks.push_back_move(pair::<
            Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
            Ptr<rt::c_void>,
        >::with_u1(callback, data));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_build_embedder_graph_callback(
        &self,
        callback: Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let it = find_ptr_wrap_iter_3(
            self.build_embedder_graph_callbacks.begin_mut(),
            self.build_embedder_graph_callbacks.end_mut(),
            Ptr::to(&mut make_pair::<
                Ptr<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>>,
                Ptr<Ptr<rt::c_void>>,
                Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
                _,
                Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
                Ptr<rt::c_void>,
            >(callback, data)),
        );
        if !eq_wrap_iter(it, self.build_embedder_graph_callbacks.end_mut()) {
            self.build_embedder_graph_callbacks.erase_pair(WrapIterFn::from_ptr(it));
        }
    }

    pub unsafe fn build_embedder_graph(&self, isolate: Ptr<isolate::Isolate>, graph: Ptr<EmbedderGraph>) {
        for cb in rt::each(
            self.build_embedder_graph_callbacks.begin_mut().__i,
            self.build_embedder_graph_callbacks.end_mut().__i,
        ) {
            rt::known(cb.first)(isolate.raw() as *mut Isolate, graph.raw(), cb.second.raw());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_get_detachedness_callback(
        &self,
        callback: Option<unsafe fn(*mut Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8>,
        data: Ptr<rt::c_void>,
    ) {
        self.get_detachedness_callback.assign_move(Ptr::to(&mut PairFn_2::with_u1(callback, data)));
    }

    // DCHECK(has_get_detachedness_callback());
    pub unsafe fn get_detachedness(&self, v8_value: Local<Value>, class_id: u16) -> NodeDetachedness {
        NodeDetachedness::from_raw(rt::known(self.get_detachedness_callback.first)(
            self.heap().isolate().raw() as *mut Isolate,
            v8_value.p().raw(),
            class_id,
            self.get_detachedness_callback.second.raw(),
        ))
    }

    pub unsafe fn copy_name_for_heap_snapshot(&self, name: Ptr<i8>) -> Ptr<i8> {
        check!(self.is_taking_snapshot, c"is_taking_snapshot_");
        self.names.get_copy(name)
    }

    pub unsafe fn take_snapshot(&self, options: HeapSnapshotOptions) -> Ptr<HeapSnapshot> {
        self.m().is_taking_snapshot = true;
        let p = rt::operator_new(size_of::<HeapSnapshot>()).cast::<HeapSnapshot>();
        p.construct(self.p());
        let mut result = p;
        // We need a stack marker here to allow deterministic passes over the stack.
        // The garbage collection and the filling of references in generate_snapshot
        // should scan the same part of the stack.
        self.heap().stack_mut().set_marker_if_needed_and_callback(rt::function_ref!({
            let result = result.p();
            move || {
                rt::object!(use_cpp_class_name = CppClassNamesAsHeapObjectNameScope::construct(self.heap().cpp_heap()));
                rt::object!(
                    generator = HeapSnapshotGenerator::construct(
                        *result,
                        options.control,
                        options.context_name_resolver,
                        self.heap(),
                        options.stack_state
                    )
                );
                if !generator.generate_snapshot() {
                    if !(*result).is_null() {
                        (*result).destroy();
                        rt::operator_delete((*result).cast::<rt::c_void>());
                    }
                    *result.m() = Ptr::null();
                } else {
                    self.snapshots.emplace_back_with_arg_3::<Ptr<Ptr<HeapSnapshot>>, _>(result);
                }
            }
        }));
        self.ids.remove_dead_entries();
        if self.native_move_listener.to_bool() {
            self.native_move_listener.arrow().cast::<MoveListenerImpl>().start_listening();
        }
        self.m().is_tracking_object_moves = true;
        self.heap().isolate().update_log_object_relocation();
        self.m().is_taking_snapshot = false;
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Implementation of --heap-snapshot-on-oom.
    /// Precondition: only call this if you have just completed a full GC cycle.
    pub unsafe fn write_snapshot_to_disk_after_gc(&self, options: HeapSnapshotOptions) {
        // We need to set a stack marker for the stack walk performed by the
        // snapshot generator to work.
        self.heap().stack_mut().set_marker_if_needed_and_callback(rt::function_ref!(move || {
            let time = V8::get_current_platform().current_clock_time_milliseconds();
            let pid = OS::get_current_process_id();
            let mut filename = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_isize(t.p().raw(), time);
                rt::object!(string, t_3 = add_str(c"v8-heap-".p(), t.live()));
                rt::object!(string, t_2 = add_string(t_3, c"-".p()));
                rt::temp!(t_4, string);
                rt::object!(string, t_5 = add_string_string(t_2, {
                    to_string(t_4.p().raw(), pid);
                    t_4.live()
                }));
                add_string(filename.p(), t_5, c".heapsnapshot".p());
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

    /// Returns the default heap snapshot options for snapshots intended for V8
    /// devs.
    pub unsafe fn get_default_heap_snapshot_options_for_testing_usage() -> HeapSnapshotOptions {
        // Since this API is intended for V8 devs, we do not treat globals as
        // roots here on purpose.
        let mut options = HeapSnapshotOptions::new();
        options.numerics_mode = NumericsMode::ExposeNumericValues;
        options.snapshot_mode = HeapSnapshotMode::ExposeInternals;
        options
    }

    /// Just takes a snapshot performing GC as part of the snapshot.
    pub unsafe fn take_snapshot_to_file(&self, options: HeapSnapshotOptions, filename: Ptr<string>) {
        let snapshot = self.take_snapshot(options);
        if snapshot.is_null() {
            return;
        }
        rt::object!(stream = FileOutputStream::construct(filename.c_str()));
        if stream.is_open() {
            rt::object!(serializer = HeapSnapshotJSONSerializer::construct(snapshot));
            serializer.serialize(stream.cast());
        } else {
            self.remove_snapshot(snapshot);
        }
    }

    pub unsafe fn take_snapshot_to_string(&self, ret: Ptr<string>, options: HeapSnapshotOptions) {
        let snapshot = self.take_snapshot(options);
        rt::object!(stream = StringOutputStream::construct());
        rt::object!(serializer = HeapSnapshotJSONSerializer::construct(snapshot));
        serializer.serialize(stream.cast());
        stream.str(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn start_sampling_heap_profiler(
        &self,
        sample_interval: usize,
        stack_depth: i32,
        flags: SamplingFlags,
        sample_context_extractor: Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>,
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

    pub unsafe fn stop_sampling_heap_profiler(&self) {
        self.sampling_heap_profiler.reset::<(), (), (), ()>(Ptr::null());
        self.maybe_clear_strings_storage();
    }

    pub unsafe fn set_sampling_heap_profiler_interval(&self, sample_interval: usize) {
        if self.sampling_heap_profiler.to_bool() {
            self.sampling_heap_profiler.set_sampling_interval(sample_interval);
        }
    }

    pub unsafe fn get_sampling_heap_profiler_samples(
        &self,
        ret: Ptr<vector<AllocationProfileSample, allocator<AllocationProfileSample>>>,
    ) {
        if !self.sampling_heap_profiler.to_bool() {
            *ret.m() = vector::new();
            return;
        }
        self.sampling_heap_profiler.get_samples(ret);
    }

    pub unsafe fn get_allocation_profile(&self) -> Ptr<AllocationProfile> {
        if self.sampling_heap_profiler.to_bool() {
            self.sampling_heap_profiler.get_allocation_profile()
        } else {
            Ptr::null()
        }
    }

    pub unsafe fn start_heap_objects_tracking(&self, track_allocations: bool) {
        self.ids.update_heap_objects_map();
        if self.native_move_listener.to_bool() {
            self.native_move_listener.arrow().cast::<MoveListenerImpl>().start_listening();
        }
        self.m().is_tracking_object_moves = true;
        self.heap().isolate().update_log_object_relocation();
        // DCHECK(!allocation_tracker);
        if track_allocations {
            self.allocation_tracker.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<AllocationTracker>()).cast::<AllocationTracker>();
                p.construct(self.ids.get(), self.names.get());
                p
            });
            self.heap().add_heap_object_allocation_tracker(self.p().cast());
        }
    }

    pub unsafe fn push_heap_objects_stats(&self, stream: Ptr<OutputStream>, timestamp_us: Ptr<isize>) -> u32 {
        self.ids.push_heap_objects_stats(stream, timestamp_us)
    }

    pub unsafe fn stop_heap_objects_tracking(&self) {
        self.ids.stop_heap_objects_tracking();
        if self.allocation_tracker.to_bool() {
            self.allocation_tracker.reset::<(), (), (), ()>(Ptr::null());
            self.maybe_clear_strings_storage();
            self.heap().remove_heap_object_allocation_tracker(self.p().cast());
        }
    }

    pub unsafe fn get_snapshots_count(&self) -> i32 { self.snapshots.size() as i32 }

    pub unsafe fn is_taking_snapshot(&self) -> bool { self.is_taking_snapshot }

    pub unsafe fn get_snapshot(&self, index: i32) -> Ptr<HeapSnapshot> { self.snapshots.at_mut(index as usize).get() }

    pub unsafe fn get_snapshot_object_id(&self, obj: DirectHandle<Object, Handle<Object>>) -> u32 {
        if !is_heap_object(obj.deref_object()) {
            return v8_profiler::HeapProfiler::UNKNOWN_OBJECT_ID;
        }
        self.ids.find_entry(cast::<HeapObject, Object, _, TaggedHeapObject>(obj.deref_object()).address())
    }

    pub unsafe fn get_snapshot_object_id_void(&self, obj: Ptr<rt::c_void>) -> u32 {
        // Try to find id of regular native node first.
        let mut id = self.ids.find_entry(obj.raw() as usize);
        // In case no id has been found, check whether there exists an entry where the
        // native objects has been merged into a V8 entry.
        if id == v8_profiler::HeapProfiler::UNKNOWN_OBJECT_ID {
            id = self.ids.find_merged_native_entry(obj);
        }
        id
    }
}

impl HeapProfilerNativeMoveListener {
    pub unsafe fn object_move_event(&self, from: usize, to: usize, size: i32) {
        self.profiler.object_move_event(from, to, size, /* is_native_object= */ true);
    }
}

impl HeapProfiler {
    pub unsafe fn object_move_event(&self, from: usize, to: usize, size: i32, is_native_object: bool) {
        let _guard = rt::scoped(MutexGuard::new(self.profiler_mutex.p()));
        let known_object = self.ids.move_object(from, to, size);
        if !known_object && self.allocation_tracker.to_bool() && !is_native_object {
            self.allocation_tracker.address_to_trace().move_object(from, to, size);
        }
    }

    pub unsafe fn allocation_event(&self, addr: usize, size: i32) {
        if self.allocation_tracker.to_bool() {
            self.allocation_tracker.allocation_event(addr, size);
        }
    }

    pub unsafe fn update_object_size_event(&self, addr: usize, size: i32) { self.ids.update_object_size(addr, size); }

    pub unsafe fn find_heap_object_by_id(&self, id: u32) -> DirectHandle<HeapObject> {
        rt::object!(
            iterator = CombinedHeapObjectIterator::construct(self.heap(), HeapObjectsFiltering::FilterUnreachable)
        );
        // Make sure that the object with the given id is still reachable.
        let mut obj = iterator.next();
        while !obj.is_null() {
            if self.ids.find_entry(obj.address()) == id {
                if is_inaccessible(obj) {
                    rt::dcheck!(is_wasm_null_heap_object(obj)); // Currently the only inaccessible object.
                    return DirectHandle::from_handle_null(self.isolate().factory().null_value());
                }
                return <DirectHandle<HeapObject>>::with_object_heap_object(obj, self.isolate());
            }
            obj = iterator.next();
        }
        DirectHandle::new()
    }

    pub unsafe fn clear_heap_object_map(&self) {
        self.ids.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<HeapObjectsMap>()).cast::<HeapObjectsMap>();
            p.construct(self.heap());
            p
        });
        if !self.allocation_tracker.to_bool() {
            if self.native_move_listener.to_bool() {
                self.native_move_listener.arrow().cast::<MoveListenerImpl>().stop_listening();
            }
            self.m().is_tracking_object_moves = false;
            self.heap().isolate().update_log_object_relocation();
        }
    }

    pub unsafe fn heap(&self) -> Ptr<Heap> { self.ids.heap() }

    pub unsafe fn isolate(&self) -> Ptr<isolate::Isolate> { self.heap().isolate() }

    #[cfg(not(feature = "libv8.so"))]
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
                    if !predicate.filter(v8_obj) {
                        break 'next;
                    }
                    objects.emplace_back_with_2_args_2(Ptr::to(&mut self.isolate().cast()), v8_obj.p());
                }
                heap_obj = heap_iterator.next();
            }
        }));
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/heap_profiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
