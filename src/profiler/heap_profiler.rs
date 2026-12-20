// Copyright 2009-2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/heap-profiler.cc, src/profiler/heap-profiler.h

use crate::include::{v8_object, v8_profiler};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_profiler::{
    AllocationProfile, AllocationProfileSample, EmbedderGraph, HeapSnapshotMode, HeapSnapshotOptions, NodeDetachedness,
    NumericsMode, OutputStream, QueryObjectPredicate, SamplingFlags,
};
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::include::v8_value::Value;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::algorithm::find_wrap_iter_3;
use crate::lib::iterator::{WrapIterFn, __wrap_iter, eq_wrap_iter};
use crate::lib::memory::{Delete, allocator, default_delete, unique_ptr};
use crate::lib::string::{add, add_str, add_str_string, string};
use crate::lib::type_traits::Call_2;
use crate::lib::utility::PairFn_2;
use crate::lib::vector::{VectorFn_2, VectorHeapSnapshot, VectorJSTypedArray, VectorObjectGlobal, VectorValueLocal, vector};
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::common::globals::GarbageCollectionReason;
use crate::src::copies::lib::algorithm::find_if_heap_snapshot;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged, handle};
use crate::src::heap::base::stack::Stack;
use crate::src::heap::combined_heap::CombinedHeapObjectIterator;
use crate::src::heap::cppgc_js::cpp_heap::MoveListenerImpl;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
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
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::profiler::allocation_tracker::{AddressToTraceMap, AllocationTracker};
use crate::src::profiler::heap_snapshot_generator::{
    HeapObjectsMap, HeapSnapshot, HeapSnapshotGenerator, HeapSnapshotJSONSerializer,
};
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfiler;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::output_stream::{FileOutputStream, StringOutputStream};
use crate::src::utils::utils::print_f;
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Platform;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{make_pair, pair};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::concurrent_marking::Construct;

/// A class which can notify the corresponding HeapProfiler when the embedder
/// heap moves its objects to different locations, so that heap snapshots can
/// generate consistent IDs for moved objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfilerNativeMoveListener {
    pub vptr: *const rt::Table,
    pub profiler: *mut HeapProfiler,
}

impl HeapProfilerNativeMoveListener {
    #[inline]
    pub unsafe fn new(profiler: *mut HeapProfiler) -> Self {
        Self { vptr: rt::table!(HEAP_PROFILER_NATIVE_MOVE_LISTENER_VTABLE), profiler }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const HeapProfilerNativeMoveListenerVtable)).delete)(this)
    }

    /// The subclass's destructor implementation should stop listening.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
        type_info: std::ptr::null(),
        slots: HeapProfilerNativeMoveListenerVtable {
            destroy: HeapProfilerNativeMoveListener::destroy,
            delete: |p0| unsafe {
                HeapProfilerNativeMoveListener::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            start_listening: |p0| rt::pure_virtual(),
            stop_listening: |p0| rt::pure_virtual(),
        },
    },));

rt::forward!(HeapProfilerNativeMoveListener as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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

impl HeapProfiler {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const HeapProfilerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn is_sampling_allocations(this: *mut Self) -> bool { (*this).sampling_heap_profiler.to_bool() }

    #[inline]
    pub unsafe fn allocation_tracker(this: *const Self) -> *mut AllocationTracker { (*this).allocation_tracker.get() }

    #[inline]
    pub unsafe fn heap_object_map(this: *const Self) -> *mut HeapObjectsMap { (*this).ids.get() }

    #[inline]
    pub unsafe fn names(this: *const Self) -> *mut StringsStorage { (*this).names.get() }

    #[inline]
    pub unsafe fn has_build_embedder_graph_callback(this: *const Self) -> bool {
        !VectorFn_2::empty(&raw const (*this).build_embedder_graph_callbacks)
    }

    #[inline]
    pub unsafe fn has_get_detachedness_callback(this: *const Self) -> bool {
        (*this).get_detachedness_callback.first.is_some()
    }

    #[inline]
    pub unsafe fn is_tracking_object_moves(this: *const Self) -> bool { (*this).is_tracking_object_moves }

    #[inline]
    pub unsafe fn set_native_move_listener(
        this: *mut Self,
        mut listener: unique_ptr<HeapProfilerNativeMoveListener, default_delete<HeapProfilerNativeMoveListener>>,
    ) {
        let _listener = rt::guard(&raw mut listener);
        unique_ptr::<HeapProfilerNativeMoveListener, default_delete<HeapProfilerNativeMoveListener>>::assign_move::<
            (),
            (),
            (),
        >(&raw mut (*this).native_move_listener, &raw mut listener);
        if Self::is_tracking_object_moves(this) && (*this).native_move_listener.to_bool() {
            MoveListenerImpl::start_listening((*this).native_move_listener.arrow() as *mut MoveListenerImpl);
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
    type_info: std::ptr::null(),
    slots: HeapProfilerVtable {
        allocation_event: HeapProfiler::allocation_event,
        move_event: |p0, p1, p2, p3| unsafe {
            HeapObjectAllocationTracker::move_event(p0 as *mut HeapObjectAllocationTracker, p1, p2, p3)
        },
        update_object_size_event: HeapProfiler::update_object_size_event,
        destroy: HeapProfiler::destroy,
        delete: |p0| unsafe {
            HeapProfiler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(HeapProfiler as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl HeapProfiler {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        *(this as *mut HeapObjectAllocationTracker) = HeapObjectAllocationTracker::new();
        (*this).base.vptr = rt::table!(HEAP_PROFILER_VTABLE);
        let p = rt::operator_new(size_of::<HeapObjectsMap>()) as *mut HeapObjectsMap;
        HeapObjectsMap::construct(p, heap);
        (*this).ids = unique_ptr::<HeapObjectsMap, default_delete<HeapObjectsMap>>::with_p(p);
        (*this).snapshots = VectorHeapSnapshot::new();
        let p_2 = rt::operator_new(size_of::<StringsStorage>()) as *mut StringsStorage;
        StringsStorage::construct(p_2, V8_FLAGS.heap_snapshot_string_limit.value());
        (*this).names = unique_ptr::<StringsStorage, default_delete<StringsStorage>>::with_p(p_2);
        (*this).allocation_tracker = unique_ptr::<AllocationTracker, default_delete<AllocationTracker>>::new();
        (*this).is_tracking_object_moves = false;
        (*this).is_taking_snapshot = false;
        Mutex::construct(&raw mut (*this).profiler_mutex);
        (*this).sampling_heap_profiler =
            unique_ptr::<SamplingHeapProfiler, default_delete<SamplingHeapProfiler>>::new();
        (*this).build_embedder_graph_callbacks = VectorFn_2::new();
        (*this).get_detachedness_callback = PairFn_2::new_fn();
        (*this).native_move_listener =
            unique_ptr::<HeapProfilerNativeMoveListener, default_delete<HeapProfilerNativeMoveListener>>::new();
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(HeapProfiler as Construct<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl HeapProfiler {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(HEAP_PROFILER_VTABLE);
        unique_ptr::<HeapProfilerNativeMoveListener, default_delete<HeapProfilerNativeMoveListener>>::destroy::<
            (),
            (),
            (),
        >(&raw mut (*this).native_move_listener);
        VectorFn_2::destroy(&raw mut (*this).build_embedder_graph_callbacks);
        unique_ptr::<SamplingHeapProfiler, default_delete<SamplingHeapProfiler>>::destroy_2::<()>(
            &raw mut (*this).sampling_heap_profiler,
        );
        Mutex::destroy(&raw mut (*this).profiler_mutex);
        unique_ptr::<AllocationTracker, default_delete<AllocationTracker>>::destroy_2::<()>(
            &raw mut (*this).allocation_tracker,
        );
        unique_ptr::<StringsStorage, default_delete<StringsStorage>>::destroy_2::<()>(&raw mut (*this).names);
        VectorHeapSnapshot::destroy_5(&raw mut (*this).snapshots);
        unique_ptr::<HeapObjectsMap, default_delete<HeapObjectsMap>>::destroy_2::<()>(&raw mut (*this).ids);
        HeapObjectAllocationTracker::destroy(this as *mut HeapObjectAllocationTracker);
    }

    pub unsafe fn delete_all_snapshots(this: *mut Self) {
        VectorHeapSnapshot::clear_3(&raw mut (*this).snapshots);
        Self::maybe_clear_strings_storage(this);
    }

    pub unsafe fn maybe_clear_strings_storage(this: *mut Self) {
        if VectorHeapSnapshot::empty(&raw const (*this).snapshots)
            && !(*this).sampling_heap_profiler.to_bool()
            && !(*this).allocation_tracker.to_bool()
            && !(*this).is_taking_snapshot
        {
            let p = rt::operator_new(size_of::<StringsStorage>()) as *mut StringsStorage;
            StringsStorage::construct(p, V8_FLAGS.heap_snapshot_string_limit.value());
            unique_ptr::<StringsStorage, default_delete<StringsStorage>>::reset::<()>(&raw mut (*this).names, p);
        }
    }

    pub unsafe fn remove_snapshot(this: *mut Self, snapshot: *mut HeapSnapshot) {
        VectorHeapSnapshot::erase_unique_ptr(
            &raw mut (*this).snapshots,
            __wrap_iter::<*const unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>::from_ptr(
                find_if_heap_snapshot(
                    VectorHeapSnapshot::begin_mut(&raw mut (*this).snapshots),
                    VectorHeapSnapshot::end_mut(&raw mut (*this).snapshots),
                    move |entry: unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>| entry.get() == snapshot,
                ),
            ),
        );
    }

    pub unsafe fn get_detached_js_wrapper_objects(ret: *mut VectorValueLocal, this: *mut Self) {
        Heap::collect_all_available_garbage(Self::heap(this), GarbageCollectionReason::HeapProfiler);
        *ret = VectorValueLocal::new();
        let _js_objects_found = rt::guard(ret);
        rt::object!(iterator = HeapObjectIterator::construct(Self::heap(this), HeapObjectsFiltering::NoFiltering));
        let mut obj = HeapObjectIterator::next(iterator);
        while !obj.is_null() {
            'next: {
                if TrustedHeapLayout::in_code_space(obj) {
                    break 'next;
                }
                if !is_js_api_wrapper_object(obj) {
                    break 'next;
                }
                // Ensure object is wrappable, otherwise get_detachedness() can crash
                let wrapper = CppHeapObjectWrapper::from_js_object(cast::<
                    TaggedHeapObject,
                    Tagged<JSObject>,
                    JSObject,
                    HeapObject,
                >(obj));
                if wrapper
                    .get_cpp_heap_wrappable(
                        IsolateForPointerCompression::new(Self::isolate(this)),
                        ANY_CPP_HEAP_POINTER,
                    )
                    .is_null()
                {
                    break 'next;
                }
                let data = Local::<Value>::from_local_object(Utils::to_local_js_object(direct_handle_tagged::<
                    Tagged<JSObject>,
                    JSObject,
                >(
                    cast::<TaggedHeapObject, Tagged<JSObject>, JSObject, HeapObject>(obj),
                    Self::isolate(this),
                )));
                let detachedness = Self::get_detachedness(this, data, 0);
                if !matches!(detachedness, NodeDetachedness::Detached) {
                    break 'next;
                }
                VectorValueLocal::push_back_copy(ret, data);
            }
            obj = HeapObjectIterator::next(iterator);
        }
        core::mem::forget(_js_objects_found);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_build_embedder_graph_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        VectorFn_2::push_back_move(
            &raw mut (*this).build_embedder_graph_callbacks,
            pair::<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>::with_u1(
                callback, data,
            ),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_build_embedder_graph_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let it = find_wrap_iter_3::<
            *mut pair<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
            pair<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
        >(
            VectorFn_2::begin_mut(&raw mut (*this).build_embedder_graph_callbacks),
            VectorFn_2::end_mut(&raw mut (*this).build_embedder_graph_callbacks),
            &make_pair::<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>(
                callback, data,
            ),
        );
        if !eq_wrap_iter::<pair<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>>(
            it,
            VectorFn_2::end_mut(&raw mut (*this).build_embedder_graph_callbacks),
        ) {
            VectorFn_2::erase_pair(&raw mut (*this).build_embedder_graph_callbacks, WrapIterFn::from_ptr(it));
        }
    }

    pub unsafe fn build_embedder_graph(this: *mut Self, isolate: *mut isolate::Isolate, graph: *mut EmbedderGraph) {
        for cb in rt::each(
            VectorFn_2::begin_mut(&raw mut (*this).build_embedder_graph_callbacks).__i,
            VectorFn_2::end_mut(&raw mut (*this).build_embedder_graph_callbacks).__i,
        ) {
            rt::known((*cb).first)(isolate as *mut Isolate, graph, (*cb).second);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_get_detachedness_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8>,
        data: *mut rt::c_void,
    ) {
        PairFn_2::assign_move(&raw mut (*this).get_detachedness_callback, &mut PairFn_2::with_u1(callback, data));
    }

    pub unsafe fn get_detachedness(this: *mut Self, v8_value: Local<Value>, class_id: u16) -> NodeDetachedness {
        NodeDetachedness::from_raw(rt::known((*this).get_detachedness_callback.first)(
            Heap::isolate(Self::heap(this)) as *mut Isolate,
            &raw const v8_value,
            class_id,
            (*this).get_detachedness_callback.second,
        ))
    }

    pub unsafe fn copy_name_for_heap_snapshot(this: *mut Self, name: *const i8) -> *const i8 {
        check!((*this).is_taking_snapshot, c"is_taking_snapshot_");
        StringsStorage::get_copy((*this).names.arrow(), name)
    }

    pub unsafe fn take_snapshot(this: *mut Self, options: HeapSnapshotOptions) -> *mut HeapSnapshot {
        (*this).is_taking_snapshot = true;
        let p = rt::operator_new(size_of::<HeapSnapshot>()) as *mut HeapSnapshot;
        HeapSnapshot::construct(p, this);
        let mut result = p;
        // We need a stack marker here to allow deterministic passes over the stack.
        // The garbage collection and the filling of references in generate_snapshot
        // should scan the same part of the stack.
        Stack::set_marker_if_needed_and_callback(
            Heap::stack_mut(Self::heap(this)),
            FunctionRef::<unsafe fn(usize)>::new::<*mut TakeSnapshotClosure, TakeSnapshotClosure>(
                &mut TakeSnapshotClosure { this_: this, options: &raw const options, result: &raw mut result },
            ),
        );
        HeapObjectsMap::remove_dead_entries((*this).ids.arrow());
        if (*this).native_move_listener.to_bool() {
            MoveListenerImpl::start_listening((*this).native_move_listener.arrow() as *mut MoveListenerImpl);
        }
        (*this).is_tracking_object_moves = true;
        isolate::Isolate::update_log_object_relocation(Heap::isolate(Self::heap(this)));
        (*this).is_taking_snapshot = false;
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeSnapshotClosure {
    pub this_: *mut HeapProfiler,
    pub options: *const HeapSnapshotOptions,
    pub result: *mut *mut HeapSnapshot,
}

impl TakeSnapshotClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::object!(
            use_cpp_class_name =
                CppClassNamesAsHeapObjectNameScope::construct(Heap::cpp_heap(HeapProfiler::heap((*this).this_)))
        );
        rt::object!(
            generator = HeapSnapshotGenerator::construct(
                *(*this).result,
                (*(*this).options).control,
                (*(*this).options).context_name_resolver,
                HeapProfiler::heap((*this).this_),
                (*(*this).options).stack_state
            )
        );
        if !HeapSnapshotGenerator::generate_snapshot(generator) {
            if !(*(*this).result).is_null() {
                HeapSnapshot::destroy(*(*this).result);
                rt::operator_delete(*(*this).result as *mut rt::c_void);
            }
            *(*this).result = std::ptr::null_mut::<HeapSnapshot>();
        } else {
            VectorHeapSnapshot::emplace_back_14::<HeapSnapshot, default_delete<HeapSnapshot>, (), ()>(
                &raw mut (*(*this).this_).snapshots,
                (*this).result,
            );
        }
    }
}

rt::forward!(TakeSnapshotClosure as Call_2: call(this: *const Self) = Self::call);

impl HeapProfiler {
    /// Implementation of --heap-snapshot-on-oom.
    /// Precondition: only call this if you have just completed a full GC cycle.
    pub unsafe fn write_snapshot_to_disk_after_gc(this: *mut Self, options: HeapSnapshotOptions) {
        // We need to set a stack marker for the stack walk performed by the
        // snapshot generator to work.
        Stack::set_marker_if_needed_and_callback(
            Heap::stack_mut(Self::heap(this)),
            FunctionRef::<unsafe fn(usize)>::new::<
                *mut WriteSnapshotToDiskAfterGCClosure,
                WriteSnapshotToDiskAfterGCClosure,
            >(&mut WriteSnapshotToDiskAfterGCClosure { this_: this, options }),
        );
        HeapObjectsMap::remove_dead_entries((*this).ids.arrow());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteSnapshotToDiskAfterGCClosure {
    pub this_: *mut HeapProfiler,
    pub options: HeapSnapshotOptions,
}

#[cfg(not(feature = "libv8.so"))]
impl WriteSnapshotToDiskAfterGCClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let time = Platform::current_clock_time_milliseconds(V8::get_current_platform());
        let pid = OS::get_current_process_id();
        let mut filename = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            add(
                t_5.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str(t_3.p(), c"v8-heap-".as_ptr(), {
                                to_string_isize(t.p(), time);
                                t.live()
                            });
                            t_3.live()
                        },
                        c"-".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    to_string(t_4.p(), pid);
                    t_4.live()
                },
            );
            add_str_string(&raw mut filename, t_5.live(), c".heapsnapshot".as_ptr());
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

rt::forward!(WriteSnapshotToDiskAfterGCClosure as Call_2: call(this: *const Self) = Self::call);

impl HeapProfiler {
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
    pub unsafe fn take_snapshot_to_file(this: *mut Self, options: HeapSnapshotOptions, filename: *mut string) {
        let snapshot = Self::take_snapshot(this, options);
        if snapshot.is_null() {
            return;
        }
        rt::object!(stream = FileOutputStream::construct(string::c_str(filename)));
        if FileOutputStream::is_open(stream) {
            rt::object!(serializer = HeapSnapshotJSONSerializer::construct(snapshot));
            HeapSnapshotJSONSerializer::serialize(serializer, stream as *mut OutputStream);
        } else {
            Self::remove_snapshot(this, snapshot);
        }
    }

    pub unsafe fn take_snapshot_to_string(ret: *mut string, this: *mut Self, options: HeapSnapshotOptions) {
        let snapshot = Self::take_snapshot(this, options);
        rt::object!(stream = StringOutputStream::construct());
        rt::object!(serializer = HeapSnapshotJSONSerializer::construct(snapshot));
        HeapSnapshotJSONSerializer::serialize(serializer, stream as *mut OutputStream);
        StringOutputStream::str(ret, stream);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn start_sampling_heap_profiler(
        this: *mut Self,
        sample_interval: usize,
        stack_depth: i32,
        flags: SamplingFlags,
        sample_context_extractor: Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>,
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

    pub unsafe fn stop_sampling_heap_profiler(this: *mut Self) {
        unique_ptr::<SamplingHeapProfiler, default_delete<SamplingHeapProfiler>>::reset::<()>(
            &raw mut (*this).sampling_heap_profiler,
            std::ptr::null_mut::<SamplingHeapProfiler>(),
        );
        Self::maybe_clear_strings_storage(this);
    }

    pub unsafe fn set_sampling_heap_profiler_interval(this: *mut Self, sample_interval: usize) {
        if (*this).sampling_heap_profiler.to_bool() {
            SamplingHeapProfiler::set_sampling_interval((*this).sampling_heap_profiler.arrow(), sample_interval);
        }
    }

    pub unsafe fn get_sampling_heap_profiler_samples(
        ret: *mut vector<AllocationProfileSample, allocator<AllocationProfileSample>>,
        this: *mut Self,
    ) {
        if !(*this).sampling_heap_profiler.to_bool() {
            *ret = vector::<AllocationProfileSample, allocator<AllocationProfileSample>>::new();
            return;
        }
        SamplingHeapProfiler::get_samples(ret, (*this).sampling_heap_profiler.arrow());
    }

    pub unsafe fn get_allocation_profile(this: *mut Self) -> *mut AllocationProfile {
        if (*this).sampling_heap_profiler.to_bool() {
            SamplingHeapProfiler::get_allocation_profile((*this).sampling_heap_profiler.arrow())
        } else {
            std::ptr::null_mut::<AllocationProfile>()
        }
    }

    pub unsafe fn start_heap_objects_tracking(this: *mut Self, track_allocations: bool) {
        HeapObjectsMap::update_heap_objects_map((*this).ids.arrow());
        if (*this).native_move_listener.to_bool() {
            MoveListenerImpl::start_listening((*this).native_move_listener.arrow() as *mut MoveListenerImpl);
        }
        (*this).is_tracking_object_moves = true;
        isolate::Isolate::update_log_object_relocation(Heap::isolate(Self::heap(this)));
        if track_allocations {
            let p = rt::operator_new(size_of::<AllocationTracker>()) as *mut AllocationTracker;
            AllocationTracker::construct(p, (*this).ids.get(), (*this).names.get());
            unique_ptr::<AllocationTracker, default_delete<AllocationTracker>>::reset::<()>(
                &raw mut (*this).allocation_tracker,
                p,
            );
            Heap::add_heap_object_allocation_tracker(Self::heap(this), this as *mut HeapObjectAllocationTracker);
        }
    }

    pub unsafe fn push_heap_objects_stats(this: *mut Self, stream: *mut OutputStream, timestamp_us: *mut isize) -> u32 {
        HeapObjectsMap::push_heap_objects_stats((*this).ids.arrow(), stream, timestamp_us)
    }

    pub unsafe fn stop_heap_objects_tracking(this: *mut Self) {
        HeapObjectsMap::stop_heap_objects_tracking((*this).ids.arrow());
        if (*this).allocation_tracker.to_bool() {
            unique_ptr::<AllocationTracker, default_delete<AllocationTracker>>::reset::<()>(
                &raw mut (*this).allocation_tracker,
                std::ptr::null_mut::<AllocationTracker>(),
            );
            Self::maybe_clear_strings_storage(this);
            Heap::remove_heap_object_allocation_tracker(Self::heap(this), this as *mut HeapObjectAllocationTracker);
        }
    }

    pub unsafe fn get_snapshots_count(this: *const Self) -> i32 {
        VectorHeapSnapshot::size(&raw const (*this).snapshots) as i32
    }

    pub unsafe fn is_taking_snapshot(this: *const Self) -> bool { (*this).is_taking_snapshot }

    pub unsafe fn get_snapshot(this: *mut Self, index: i32) -> *mut HeapSnapshot {
        (*VectorHeapSnapshot::at_mut(&raw mut (*this).snapshots, index as usize)).get()
    }

    pub unsafe fn get_snapshot_object_id(this: *mut Self, obj: DirectHandle<Object>) -> u32 {
        if !is_heap_object(obj.deref_object()) {
            return v8_profiler::HeapProfiler::UNKNOWN_OBJECT_ID;
        }
        HeapObjectsMap::find_entry(
            (*this).ids.arrow(),
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj.deref_object()).address(),
        )
    }

    pub unsafe fn get_snapshot_object_id_void(this: *mut Self, obj: *mut rt::c_void) -> u32 {
        // Try to find id of regular native node first.
        let mut id = HeapObjectsMap::find_entry((*this).ids.arrow(), obj as usize);
        // In case no id has been found, check whether there exists an entry where the
        // native objects has been merged into a V8 entry.
        if id == v8_profiler::HeapProfiler::UNKNOWN_OBJECT_ID {
            id = HeapObjectsMap::find_merged_native_entry((*this).ids.arrow(), obj);
        }
        id
    }
}

impl HeapProfilerNativeMoveListener {
    pub unsafe fn object_move_event(this: *mut Self, from: usize, to: usize, size: i32) {
        HeapProfiler::object_move_event((*this).profiler, from, to, size, /* is_native_object= */ true);
    }
}

impl HeapProfiler {
    pub unsafe fn object_move_event(this: *mut Self, from: usize, to: usize, size: i32, is_native_object: bool) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).profiler_mutex));
        let known_object = HeapObjectsMap::move_object((*this).ids.arrow(), from, to, size);
        if !known_object && (*this).allocation_tracker.to_bool() && !is_native_object {
            AddressToTraceMap::move_object(
                AllocationTracker::address_to_trace((*this).allocation_tracker.arrow()),
                from,
                to,
                size,
            );
        }
    }

    pub unsafe fn allocation_event(this: *mut Self, addr: usize, size: i32) {
        if (*this).allocation_tracker.to_bool() {
            AllocationTracker::allocation_event((*this).allocation_tracker.arrow(), addr, size);
        }
    }

    pub unsafe fn update_object_size_event(this: *mut Self, addr: usize, size: i32) {
        HeapObjectsMap::update_object_size((*this).ids.arrow(), addr, size);
    }

    pub unsafe fn find_heap_object_by_id(this: *mut Self, id: u32) -> DirectHandle<HeapObject> {
        rt::object!(
            iterator = CombinedHeapObjectIterator::construct(Self::heap(this), HeapObjectsFiltering::FilterUnreachable)
        );
        // Make sure that the object with the given id is still reachable.
        let mut obj = CombinedHeapObjectIterator::next(iterator);
        while !obj.is_null() {
            if HeapObjectsMap::find_entry((*this).ids.arrow(), obj.address()) == id {
                if is_inaccessible(obj) {
                    return DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
                        isolate::Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    ));
                }
                return DirectHandle::<HeapObject>::with_object_heap_object(obj, Self::isolate(this));
            }
            obj = CombinedHeapObjectIterator::next(iterator);
        }
        DirectHandle::new()
    }

    pub unsafe fn clear_heap_object_map(this: *mut Self) {
        let p = rt::operator_new(size_of::<HeapObjectsMap>()) as *mut HeapObjectsMap;
        HeapObjectsMap::construct(p, Self::heap(this));
        unique_ptr::<HeapObjectsMap, default_delete<HeapObjectsMap>>::reset::<()>(&raw mut (*this).ids, p);
        if !(*this).allocation_tracker.to_bool() {
            if (*this).native_move_listener.to_bool() {
                MoveListenerImpl::stop_listening((*this).native_move_listener.arrow() as *mut MoveListenerImpl);
            }
            (*this).is_tracking_object_moves = false;
            isolate::Isolate::update_log_object_relocation(Heap::isolate(Self::heap(this)));
        }
    }

    pub unsafe fn heap(this: *const Self) -> *mut Heap { HeapObjectsMap::heap((*this).ids.arrow()) }

    pub unsafe fn isolate(this: *const Self) -> *mut isolate::Isolate { Heap::isolate(Self::heap(this)) }

    pub unsafe fn query_objects(
        this: *mut Self,
        context: DirectHandle<Context>,
        predicate: *mut QueryObjectPredicate,
        objects: *mut VectorObjectGlobal,
    ) {
        // We need a stack marker here to allow deterministic passes over the stack.
        // The garbage collection and the two object heap iterators should scan the
        // same part of the stack.
        Stack::set_marker_if_needed_and_callback(
            Heap::stack_mut(Self::heap(this)),
            FunctionRef::<unsafe fn(usize)>::new::<*mut QueryObjectsClosure, QueryObjectsClosure>(
                &mut QueryObjectsClosure { this_: this, predicate, objects },
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryObjectsClosure {
    pub this_: *mut HeapProfiler,
    pub predicate: *mut QueryObjectPredicate,
    pub objects: *mut VectorObjectGlobal,
}

#[cfg(not(feature = "libv8.so"))]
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
                if !QueryObjectPredicate::filter((*this).predicate, v8_obj) {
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

rt::forward!(QueryObjectsClosure as Call_2: call(this: *const Self) = Self::call);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/heap_profiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
