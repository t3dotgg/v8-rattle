// Copyright 2009-2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/heap-profiler.cc, src/profiler/heap-profiler.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_platform::Platform;
use crate::include::v8_profiler::{
    AllocationProfile, EmbedderGraph, EmbedderGraph_Node_Detachedness, HeapProfiler_HeapSnapshotOptions,
    HeapProfiler_SamplingFlags, OutputStream, QueryObjectPredicate, QueryObjectPredicate_vtable,
    embedder_graph_node_detachedness, heap_profiler_heap_snapshot_mode, heap_profiler_numerics_mode,
};
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__algorithm::find::find___wrap_iter_pair_fn_void_ptr_ptr;
use crate::lib::__algorithm::find_if::find_if_35e1;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AllocationTracker, unique_ptr_HeapObjectsMap, unique_ptr_HeapProfilerNativeMoveListener,
    unique_ptr_HeapSnapshot, unique_ptr_SamplingHeapProfiler, unique_ptr_StringsStorage,
};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, __Cr_pair_fn_void_ptr_6cd87, __Cr_pair_fn_void_ptr_b2c61};
use crate::lib::__vector::vector::{
    __Cr_vector_pair_fn_void_ptr_44f57, vector_Global_Object, vector_Handle_JSTypedArray, vector_Local_Value,
    vector_Sample, vector_unique_ptr_HeapSnapshot,
};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::common::globals::garbage_collection_reason;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::heap::base::stack::Stack;
use crate::src::heap::combined_heap::CombinedHeapObjectIterator;
use crate::src::heap::cppgc_js::cpp_heap::MoveListenerImpl;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{CppClassNamesAsHeapObjectNameScope, Heap, HeapObjectAllocationTracker, HeapObjectIterator};
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::init::v8::V8;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::{
    HeapObject, IsFeedbackVector_Tagged_HeapObject, IsJSApiWrapperObject, IsJSExternalObject_Tagged_HeapObject,
    IsJSObject_Tagged_HeapObject, IsJSTypedArray_Tagged_HeapObject,
};
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::IsInaccessible;
use crate::src::profiler::allocation_tracker::{AddressToTraceMap, AllocationTracker};
use crate::src::profiler::heap_snapshot_generator::{
    HeapObjectsMap, HeapSnapshot, HeapSnapshotGenerator, HeapSnapshotJSONSerializer,
};
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfiler;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::output_stream::{FileOutputStream, StringOutputStream};
use crate::src::utils::utils::PrintF;
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_isize};

impl HeapProfiler {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        *(this as *mut HeapObjectAllocationTracker) = HeapObjectAllocationTracker::new();
        (*this).base.vptr = &raw const HeapProfiler_VTABLE.0.0.slots as *const rt::Table;
        let p_1 = rt::operator_new(size_of::<HeapObjectsMap>()) as *mut HeapObjectsMap;
        HeapObjectsMap::ctor(p_1, heap);
        (*this).ids_ = unique_ptr_HeapObjectsMap::new_165(p_1);
        (*this).snapshots_ = vector_unique_ptr_HeapSnapshot::new();
        let p_2 = rt::operator_new(size_of::<StringsStorage>()) as *mut StringsStorage;
        StringsStorage::ctor(p_2, (*v8_flags.p()).heap_snapshot_string_limit.value());
        (*this).names_ = unique_ptr_StringsStorage::new_165(p_2);
        (*this).allocation_tracker_ = unique_ptr_AllocationTracker::new_157();
        (*this).is_tracking_object_moves_ = false;
        (*this).is_taking_snapshot_ = false;
        Mutex::ctor(&raw mut (*this).profiler_mutex_);
        (*this).sampling_heap_profiler_ = unique_ptr_SamplingHeapProfiler::new_157();
        (*this).build_embedder_graph_callbacks_ = __Cr_vector_pair_fn_void_ptr_44f57::new();
        (*this).get_detachedness_callback_ = __Cr_pair_fn_void_ptr_6cd87::new_84fa();
        (*this).native_move_listener_ = unique_ptr_HeapProfilerNativeMoveListener::new_157();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const HeapProfiler_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_HeapProfilerNativeMoveListener::__Cr_dtor_3bfe7(&raw mut (*this).native_move_listener_);
        __Cr_vector_pair_fn_void_ptr_44f57::__Cr_dtor_6810b(&raw mut (*this).build_embedder_graph_callbacks_);
        unique_ptr_SamplingHeapProfiler::__Cr_dtor_db20d(&raw mut (*this).sampling_heap_profiler_);
        Mutex::dtor(&raw mut (*this).profiler_mutex_);
        unique_ptr_AllocationTracker::__Cr_dtor_f6df9(&raw mut (*this).allocation_tracker_);
        unique_ptr_StringsStorage::__Cr_dtor_93d6d(&raw mut (*this).names_);
        vector_unique_ptr_HeapSnapshot::__Cr_dtor_dd487(&raw mut (*this).snapshots_);
        unique_ptr_HeapObjectsMap::__Cr_dtor_a7f81(&raw mut (*this).ids_);
        HeapObjectAllocationTracker::dtor(this as *mut HeapObjectAllocationTracker);
    }

    pub unsafe fn DeleteAllSnapshots(this: *mut Self) {
        vector_unique_ptr_HeapSnapshot::__Cr_clear_b08e8(&raw mut (*this).snapshots_);
        Self::MaybeClearStringsStorage(this);
    }

    pub unsafe fn MaybeClearStringsStorage(this: *mut Self) {
        if vector_unique_ptr_HeapSnapshot::empty(&raw const (*this).snapshots_)
            && !(*this).sampling_heap_profiler_.to_bool()
            && !(*this).allocation_tracker_.to_bool()
            && !(*this).is_taking_snapshot_
        {
            let p_1 = rt::operator_new(size_of::<StringsStorage>()) as *mut StringsStorage;
            StringsStorage::ctor(p_1, (*v8_flags.p()).heap_snapshot_string_limit.value());
            unique_ptr_StringsStorage::reset_StringsStorage_ptr(&raw mut (*this).names_, p_1);
        }
    }

    pub unsafe fn RemoveSnapshot(this: *mut Self, mut snapshot: *mut HeapSnapshot) {
        vector_unique_ptr_HeapSnapshot::erase___wrap_iter_9143(
            &raw mut (*this).snapshots_,
            __wrap_iter::<*const unique_ptr_HeapSnapshot>::new_T_56(find_if_35e1(
                vector_unique_ptr_HeapSnapshot::begin(&raw mut (*this).snapshots_),
                vector_unique_ptr_HeapSnapshot::end(&raw mut (*this).snapshots_),
                HeapProfiler_RemoveSnapshot_Lambda { snapshot: &raw mut snapshot },
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfiler_RemoveSnapshot_Lambda {
    pub snapshot: *mut *mut HeapSnapshot,
}

impl HeapProfiler_RemoveSnapshot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: unique_ptr_HeapSnapshot) -> bool { entry.get() == *(*this).snapshot }
}

impl HeapProfiler {
    pub unsafe fn GetDetachedJSWrapperObjects(ret: *mut vector_Local_Value, this: *mut Self) {
        Heap::CollectAllAvailableGarbage(Self::heap(this), garbage_collection_reason::kHeapProfiler);
        *ret = vector_Local_Value::new();
        let _js_objects_found = rt::guard(ret);
        rt::local!(iterator, HeapObjectIterator);
        HeapObjectIterator::ctor(iterator, Self::heap(this), HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(iterator);
        let mut obj = HeapObjectIterator::Next(iterator);
        while !obj.is_null() {
            'next: {
                if TrustedHeapLayout::InCodeSpace(obj) {
                    break 'next;
                }
                if !IsJSApiWrapperObject(obj) {
                    break 'next;
                }
                // Ensure object is wrappable, otherwise GetDetachedness() can crash
                let wrapper = CppHeapObjectWrapper::new(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<
                    JSObject,
                >(obj, SourceLocation::CurrentIfDebug()));
                if wrapper
                    .GetCppHeapWrappable(
                        IsolateForPointerCompression::new_Isolate(Self::isolate(this)),
                        kAnyCppHeapPointer,
                    )
                    .is_null()
                {
                    break 'next;
                }
                let data = Local::<Value>::new_T_373::<Object>(Utils::ToLocal_DirectHandle_JSObject(
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSObject>(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSObject>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        Self::isolate(this),
                    ),
                ));
                let detachedness = Self::GetDetachedness(this, data, 0);
                if detachedness != embedder_graph_node_detachedness::kDetached {
                    break 'next;
                }
                vector_Local_Value::__Cr_push_back_T_7444b(ret, data);
            }
            obj = HeapObjectIterator::Next(iterator);
        }
        core::mem::forget(_js_objects_found);
    }

    pub unsafe fn AddBuildEmbedderGraphCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        __Cr_vector_pair_fn_void_ptr_44f57::__Cr_push_back_T_780bf(
            &raw mut (*this).build_embedder_graph_callbacks_,
            __Cr_pair_fn_void_ptr_b2c61::__Cr_new_T_T_155_a811d(callback, data),
        );
    }

    pub unsafe fn RemoveBuildEmbedderGraphCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let it = find___wrap_iter_pair_fn_void_ptr_ptr::<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>(
            __Cr_vector_pair_fn_void_ptr_44f57::begin(&raw mut (*this).build_embedder_graph_callbacks_),
            __Cr_vector_pair_fn_void_ptr_44f57::end(&raw mut (*this).build_embedder_graph_callbacks_),
            &__Cr_make_pair_T_T_525_9be21::<
                Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
                *mut rt::c_void,
            >(callback, data),
        );
        if !__Cr_op_eq_T_T_bc68b::<__Cr_pair_fn_void_ptr_b2c61>(
            it,
            __Cr_vector_pair_fn_void_ptr_44f57::end(&raw mut (*this).build_embedder_graph_callbacks_),
        ) {
            __Cr_vector_pair_fn_void_ptr_44f57::__Cr_erase_T_56839(
                &raw mut (*this).build_embedder_graph_callbacks_,
                __wrap_iter::<*const __Cr_pair_fn_void_ptr_b2c61>::new_T_56(it),
            );
        }
    }

    pub unsafe fn BuildEmbedderGraph(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        graph: *mut EmbedderGraph,
    ) {
        for cb in rt::each(
            __Cr_vector_pair_fn_void_ptr_44f57::begin(&raw mut (*this).build_embedder_graph_callbacks_).__i_,
            __Cr_vector_pair_fn_void_ptr_44f57::end(&raw mut (*this).build_embedder_graph_callbacks_).__i_,
        ) {
            rt::known((*cb).first)(isolate as *mut Isolate, graph, (*cb).second);
        }
    }

    pub unsafe fn SetGetDetachednessCallback(
        this: *mut Self,
        callback: Option<
            unsafe fn(*mut Isolate, *const Local<Value>, u16, *mut rt::c_void) -> EmbedderGraph_Node_Detachedness,
        >,
        data: *mut rt::c_void,
    ) {
        __Cr_pair_fn_void_ptr_6cd87::__Cr_op_assign_T_a1b69(
            &raw mut (*this).get_detachedness_callback_,
            &mut __Cr_pair_fn_void_ptr_6cd87::__Cr_new_T_T_155_a811d(callback, data),
        );
    }

    pub unsafe fn GetDetachedness(
        this: *mut Self,
        v8_value: Local<Value>,
        class_id: u16,
    ) -> EmbedderGraph_Node_Detachedness {
        rt::known((*this).get_detachedness_callback_.first)(
            Heap::isolate(Self::heap(this)) as *mut Isolate,
            &raw const v8_value,
            class_id,
            (*this).get_detachedness_callback_.second,
        )
    }

    pub unsafe fn CopyNameForHeapSnapshot(this: *mut Self, name: *const i8) -> *const i8 {
        rt::check!((*this).is_taking_snapshot_, V8_Fatal, c"is_taking_snapshot_");
        StringsStorage::GetCopy((*this).names_.op_arrow(), name)
    }

    pub unsafe fn TakeSnapshot(this: *mut Self, options: HeapProfiler_HeapSnapshotOptions) -> *mut HeapSnapshot {
        (*this).is_taking_snapshot_ = true;
        let p_1 = rt::operator_new(size_of::<HeapSnapshot>()) as *mut HeapSnapshot;
        HeapSnapshot::ctor(p_1, this);
        let mut result = p_1;
        // We need a stack marker here to allow deterministic passes over the stack.
        // The garbage collection and the filling of references in GenerateSnapshot
        // should scan the same part of the stack.
        Stack::base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_9aa69(
            Heap::stack(Self::heap(this)),
            HeapProfiler_TakeSnapshot_Lambda { this_: this, options: &raw const options, result: &raw mut result },
        );
        HeapObjectsMap::RemoveDeadEntries((*this).ids_.op_arrow());
        if (*this).native_move_listener_.to_bool() {
            let this_2 = (*this).native_move_listener_.op_arrow();
            MoveListenerImpl::StartListening(this_2 as *mut MoveListenerImpl);
        }
        (*this).is_tracking_object_moves_ = true;
        crate::src::execution::isolate::Isolate::UpdateLogObjectRelocation(Heap::isolate(Self::heap(this)));
        (*this).is_taking_snapshot_ = false;
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfiler_TakeSnapshot_Lambda {
    pub this_: *mut HeapProfiler,
    pub options: *const HeapProfiler_HeapSnapshotOptions,
    pub result: *mut *mut HeapSnapshot,
}

impl HeapProfiler_TakeSnapshot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::local!(use_cpp_class_name, CppClassNamesAsHeapObjectNameScope);
        CppClassNamesAsHeapObjectNameScope::ctor(use_cpp_class_name, Heap::cpp_heap(HeapProfiler::heap((*this).this_)));
        let _use_cpp_class_name = rt::guard(use_cpp_class_name);
        rt::local!(generator, HeapSnapshotGenerator);
        HeapSnapshotGenerator::ctor(
            generator,
            *(*this).result,
            (*(*this).options).control,
            (*(*this).options).context_name_resolver,
            HeapProfiler::heap((*this).this_),
            (*(*this).options).stack_state,
        );
        let _generator = rt::guard(generator);
        if !HeapSnapshotGenerator::GenerateSnapshot(generator) {
            if !(*(*this).result).is_null() {
                HeapSnapshot::dtor(*(*this).result);
                rt::operator_delete(*(*this).result as *mut rt::c_void);
            }
            *(*this).result = std::ptr::null_mut::<HeapSnapshot>();
        } else {
            vector_unique_ptr_HeapSnapshot::__Cr_emplace_back_T_1091_d12f9(
                &raw mut (*(*this).this_).snapshots_,
                (*this).result,
            );
        }
    }
}

impl HeapProfiler {
    /// Implementation of --heap-snapshot-on-oom.
    /// Precondition: only call this if you have just completed a full GC cycle.
    pub unsafe fn WriteSnapshotToDiskAfterGC(this: *mut Self, options: HeapProfiler_HeapSnapshotOptions) {
        // We need to set a stack marker for the stack walk performed by the
        // snapshot generator to work.
        Stack::base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_18b75(
            Heap::stack(Self::heap(this)),
            HeapProfiler_WriteSnapshotToDiskAfterGC_Lambda { this_: this, options },
        );
        HeapObjectsMap::RemoveDeadEntries((*this).ids_.op_arrow());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfiler_WriteSnapshotToDiskAfterGC_Lambda {
    pub this_: *mut HeapProfiler,
    pub options: HeapProfiler_HeapSnapshotOptions,
}

impl HeapProfiler_WriteSnapshotToDiskAfterGC_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let this_1 = V8::GetCurrentPlatform();
        let time: isize = Platform::CurrentClockTimeMilliseconds(this_1);
        let pid = OS::GetCurrentProcessId();
        let mut filename = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_2.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_4.p(), c"v8-heap-".as_ptr(), {
                                to_string_isize(t_5.p(), time);
                                t_5.live()
                            });
                            t_4.live()
                        },
                        c"-".as_ptr(),
                    );
                    t_3.live()
                },
                {
                    to_string_i32(t_6.p(), pid);
                    t_6.live()
                },
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut filename,
                t_2.live(),
                c".heapsnapshot".as_ptr(),
            );
        }
        let _filename = rt::guard(&raw mut filename);
        if !(*v8_flags.p()).heap_snapshot_path.value().is_null() {
            <basic_string<i8>>::op_assign_i8_ptr(&raw mut filename, (*v8_flags.p()).heap_snapshot_path.value());
        }
        let p_7 = rt::operator_new(size_of::<HeapSnapshot>()) as *mut HeapSnapshot;
        HeapSnapshot::ctor(p_7, (*this).this_);
        let mut result = unique_ptr_HeapSnapshot::new_165(p_7);
        let _result = rt::guard(&raw mut result);
        rt::local!(generator, HeapSnapshotGenerator);
        HeapSnapshotGenerator::ctor(
            generator,
            result.get(),
            (*this).options.control,
            (*this).options.context_name_resolver,
            HeapProfiler::heap((*this).this_),
            (*this).options.stack_state,
        );
        let _generator = rt::guard(generator);
        if !HeapSnapshotGenerator::GenerateSnapshotAfterGC(generator) {
            return;
        }
        rt::local!(stream, FileOutputStream);
        FileOutputStream::ctor(stream, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const filename));
        let _stream = rt::guard(stream);
        if FileOutputStream::IsOpen(stream) {
            rt::local!(serializer, HeapSnapshotJSONSerializer);
            HeapSnapshotJSONSerializer::ctor(serializer, result.get());
            let _serializer = rt::guard(serializer);
            HeapSnapshotJSONSerializer::Serialize(serializer, stream as *mut OutputStream);
            PrintF(
                c"Wrote heap snapshot to %s.\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const filename)),
            );
        } else {
            PrintF(
                c"Failed to open heap snapshot file '%s' for writing.\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const filename)),
            );
        }
    }
}

impl HeapProfiler {
    /// Returns the default heap snapshot options for snapshots intended for V8
    /// devs.
    pub unsafe fn GetDefaultHeapSnapshotOptionsForTestingUsage() -> HeapProfiler_HeapSnapshotOptions {
        // Since this API is intended for V8 devs, we do not treat globals as
        // roots here on purpose.
        let mut options = HeapProfiler_HeapSnapshotOptions::new();
        options.numerics_mode = heap_profiler_numerics_mode::kExposeNumericValues;
        options.snapshot_mode = heap_profiler_heap_snapshot_mode::kExposeInternals;
        options
    }

    /// Just takes a snapshot performing GC as part of the snapshot.
    pub unsafe fn TakeSnapshotToFile(
        this: *mut Self,
        options: HeapProfiler_HeapSnapshotOptions,
        filename: *mut basic_string<i8>,
    ) {
        let snapshot = Self::TakeSnapshot(this, options);
        if snapshot.is_null() {
            return;
        }
        rt::local!(stream, FileOutputStream);
        FileOutputStream::ctor(stream, <basic_string<i8>>::__Cr_c_str_const_e0295(filename));
        let _stream = rt::guard(stream);
        if FileOutputStream::IsOpen(stream) {
            rt::local!(serializer, HeapSnapshotJSONSerializer);
            HeapSnapshotJSONSerializer::ctor(serializer, snapshot);
            let _serializer = rt::guard(serializer);
            HeapSnapshotJSONSerializer::Serialize(serializer, stream as *mut OutputStream);
        } else {
            Self::RemoveSnapshot(this, snapshot);
        }
    }

    pub unsafe fn TakeSnapshotToString(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        options: HeapProfiler_HeapSnapshotOptions,
    ) {
        let snapshot = Self::TakeSnapshot(this, options);
        rt::local!(stream, StringOutputStream);
        StringOutputStream::ctor(stream);
        let _stream = rt::guard(stream);
        rt::local!(serializer, HeapSnapshotJSONSerializer);
        HeapSnapshotJSONSerializer::ctor(serializer, snapshot);
        let _serializer = rt::guard(serializer);
        HeapSnapshotJSONSerializer::Serialize(serializer, stream as *mut OutputStream);
        StringOutputStream::str_(ret, stream);
    }

    pub unsafe fn StartSamplingHeapProfiler(
        this: *mut Self,
        sample_interval: usize,
        stack_depth: i32,
        flags: HeapProfiler_SamplingFlags,
        sample_context_extractor: Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>,
    ) -> bool {
        if (*this).sampling_heap_profiler_.to_bool() {
            return false;
        }
        let p_1 = rt::operator_new(size_of::<SamplingHeapProfiler>()) as *mut SamplingHeapProfiler;
        SamplingHeapProfiler::ctor(
            p_1,
            Self::heap(this),
            (*this).names_.get(),
            sample_interval,
            stack_depth,
            flags,
            sample_context_extractor,
        );
        unique_ptr_SamplingHeapProfiler::reset_SamplingHeapProfiler_ptr(&raw mut (*this).sampling_heap_profiler_, p_1);
        true
    }

    pub unsafe fn StopSamplingHeapProfiler(this: *mut Self) {
        unique_ptr_SamplingHeapProfiler::reset_SamplingHeapProfiler_ptr(
            &raw mut (*this).sampling_heap_profiler_,
            std::ptr::null_mut::<SamplingHeapProfiler>(),
        );
        Self::MaybeClearStringsStorage(this);
    }

    pub unsafe fn SetSamplingHeapProfilerInterval(this: *mut Self, sample_interval: usize) {
        if (*this).sampling_heap_profiler_.to_bool() {
            SamplingHeapProfiler::SetSamplingInterval((*this).sampling_heap_profiler_.op_arrow(), sample_interval);
        }
    }

    pub unsafe fn GetSamplingHeapProfilerSamples(ret: *mut vector_Sample, this: *mut Self) {
        if !(*this).sampling_heap_profiler_.to_bool() {
            *ret = vector_Sample::new();
            return;
        }
        SamplingHeapProfiler::GetSamples(ret, (*this).sampling_heap_profiler_.op_arrow());
    }

    pub unsafe fn GetAllocationProfile(this: *mut Self) -> *mut AllocationProfile {
        if (*this).sampling_heap_profiler_.to_bool() {
            SamplingHeapProfiler::GetAllocationProfile((*this).sampling_heap_profiler_.op_arrow())
        } else {
            std::ptr::null_mut::<AllocationProfile>()
        }
    }

    pub unsafe fn StartHeapObjectsTracking(this: *mut Self, track_allocations: bool) {
        HeapObjectsMap::UpdateHeapObjectsMap((*this).ids_.op_arrow());
        if (*this).native_move_listener_.to_bool() {
            let this_1 = (*this).native_move_listener_.op_arrow();
            MoveListenerImpl::StartListening(this_1 as *mut MoveListenerImpl);
        }
        (*this).is_tracking_object_moves_ = true;
        crate::src::execution::isolate::Isolate::UpdateLogObjectRelocation(Heap::isolate(Self::heap(this)));
        if track_allocations {
            let p_2 = rt::operator_new(size_of::<AllocationTracker>()) as *mut AllocationTracker;
            AllocationTracker::ctor(p_2, (*this).ids_.get(), (*this).names_.get());
            unique_ptr_AllocationTracker::reset_AllocationTracker_ptr(&raw mut (*this).allocation_tracker_, p_2);
            Heap::AddHeapObjectAllocationTracker(Self::heap(this), this as *mut HeapObjectAllocationTracker);
        }
    }

    pub unsafe fn PushHeapObjectsStats(this: *mut Self, stream: *mut OutputStream, timestamp_us: *mut isize) -> u32 {
        HeapObjectsMap::PushHeapObjectsStats((*this).ids_.op_arrow(), stream, timestamp_us)
    }

    pub unsafe fn StopHeapObjectsTracking(this: *mut Self) {
        HeapObjectsMap::StopHeapObjectsTracking((*this).ids_.op_arrow());
        if (*this).allocation_tracker_.to_bool() {
            unique_ptr_AllocationTracker::reset_AllocationTracker_ptr(
                &raw mut (*this).allocation_tracker_,
                std::ptr::null_mut::<AllocationTracker>(),
            );
            Self::MaybeClearStringsStorage(this);
            Heap::RemoveHeapObjectAllocationTracker(Self::heap(this), this as *mut HeapObjectAllocationTracker);
        }
    }

    pub unsafe fn GetSnapshotsCount(this: *const Self) -> i32 {
        vector_unique_ptr_HeapSnapshot::size(&raw const (*this).snapshots_) as i32
    }

    pub unsafe fn IsTakingSnapshot(this: *const Self) -> bool { (*this).is_taking_snapshot_ }

    pub unsafe fn GetSnapshot(this: *mut Self, index: i32) -> *mut HeapSnapshot {
        (*vector_unique_ptr_HeapSnapshot::__Cr_at_usize_ca7ed(&raw mut (*this).snapshots_, index as usize)).get()
    }

    pub unsafe fn GetSnapshotObjectId_DirectHandle_Object(
        this: *mut Self,
        obj: DirectHandle<crate::src::objects::objects::Object>,
    ) -> u32 {
        if !IsHeapObject(obj.internal_op_deref_const_1a7e3()) {
            return crate::include::v8_profiler::HeapProfiler::kUnknownObjectId;
        }
        HeapObjectsMap::FindEntry(
            (*this).ids_.op_arrow(),
            Cast_HeapObject_Object_Tagged(obj.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                .address(),
        )
    }

    pub unsafe fn GetSnapshotObjectId(this: *mut Self, obj: *mut rt::c_void) -> u32 {
        // Try to find id of regular native node first.
        let mut id = HeapObjectsMap::FindEntry((*this).ids_.op_arrow(), obj as usize);
        // In case no id has been found, check whether there exists an entry where the
        // native objects has been merged into a V8 entry.
        if id == crate::include::v8_profiler::HeapProfiler::kUnknownObjectId {
            id = HeapObjectsMap::FindMergedNativeEntry((*this).ids_.op_arrow(), obj);
        }
        id
    }
}

impl HeapProfilerNativeMoveListener {
    pub unsafe fn ObjectMoveEvent(this: *mut Self, from: usize, to: usize, size: i32) {
        HeapProfiler::ObjectMoveEvent((*this).profiler_, from, to, size, /* is_native_object= */ true);
    }
}

impl HeapProfiler {
    pub unsafe fn ObjectMoveEvent(this: *mut Self, from: usize, to: usize, size: i32, is_native_object: bool) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).profiler_mutex_));
        let known_object = HeapObjectsMap::MoveObject((*this).ids_.op_arrow(), from, to, size);
        if !known_object && (*this).allocation_tracker_.to_bool() && !is_native_object {
            AddressToTraceMap::MoveObject(
                AllocationTracker::address_to_trace((*this).allocation_tracker_.op_arrow()),
                from,
                to,
                size,
            );
        }
    }

    pub unsafe fn AllocationEvent(this: *mut Self, addr: usize, size: i32) {
        if (*this).allocation_tracker_.to_bool() {
            AllocationTracker::AllocationEvent((*this).allocation_tracker_.op_arrow(), addr, size);
        }
    }

    pub unsafe fn UpdateObjectSizeEvent(this: *mut Self, addr: usize, size: i32) {
        HeapObjectsMap::UpdateObjectSize((*this).ids_.op_arrow(), addr, size);
    }

    pub unsafe fn FindHeapObjectById(this: *mut Self, id: u32) -> DirectHandle<HeapObject> {
        rt::local!(iterator, CombinedHeapObjectIterator);
        CombinedHeapObjectIterator::ctor(iterator, Self::heap(this), HeapObjectIterator::kFilterUnreachable);
        let _iterator = rt::guard(iterator);
        // Make sure that the object with the given id is still reachable.
        let mut obj = CombinedHeapObjectIterator::Next(iterator);
        while !obj.is_null() {
            if HeapObjectsMap::FindEntry((*this).ids_.op_arrow(), obj.address()) == id {
                if IsInaccessible(obj) {
                    return DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<Null>(
                        FactoryBase::<Factory>::internal_null_value_df4cf(
                            crate::src::execution::isolate::Isolate::factory(Self::isolate(this))
                                as *mut FactoryBase<Factory>,
                        ),
                    );
                }
                return DirectHandle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(obj, Self::isolate(this));
            }
            obj = CombinedHeapObjectIterator::Next(iterator);
        }
        DirectHandle::<HeapObject>::new()
    }

    pub unsafe fn ClearHeapObjectMap(this: *mut Self) {
        let p_1 = rt::operator_new(size_of::<HeapObjectsMap>()) as *mut HeapObjectsMap;
        HeapObjectsMap::ctor(p_1, Self::heap(this));
        unique_ptr_HeapObjectsMap::reset_HeapObjectsMap_ptr(&raw mut (*this).ids_, p_1);
        if !(*this).allocation_tracker_.to_bool() {
            if (*this).native_move_listener_.to_bool() {
                let this_2 = (*this).native_move_listener_.op_arrow();
                MoveListenerImpl::StopListening(this_2 as *mut MoveListenerImpl);
            }
            (*this).is_tracking_object_moves_ = false;
            crate::src::execution::isolate::Isolate::UpdateLogObjectRelocation(Heap::isolate(Self::heap(this)));
        }
    }

    pub unsafe fn heap(this: *const Self) -> *mut Heap { HeapObjectsMap::heap((*this).ids_.op_arrow()) }

    pub unsafe fn isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        Heap::isolate(Self::heap(this))
    }

    pub unsafe fn QueryObjects(
        this: *mut Self,
        context: DirectHandle<Context>,
        predicate: *mut QueryObjectPredicate,
        objects: *mut vector_Global_Object,
    ) {
        // We need a stack marker here to allow deterministic passes over the stack.
        // The garbage collection and the two object heap iterators should scan the
        // same part of the stack.
        Stack::base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_9a6dd(
            Heap::stack(Self::heap(this)),
            HeapProfiler_QueryObjects_Lambda { this_: this, predicate, objects },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfiler_QueryObjects_Lambda {
    pub this_: *mut HeapProfiler,
    pub predicate: *mut QueryObjectPredicate,
    pub objects: *mut vector_Global_Object,
}

impl HeapProfiler_QueryObjects_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let _handle_scope = rt::scoped(HandleScope::new(HeapProfiler::isolate((*this).this_)));
            let mut on_heap_typed_arrays = vector_Handle_JSTypedArray::new();
            let _on_heap_typed_arrays = rt::guard(&raw mut on_heap_typed_arrays);
            rt::local!(heap_iterator, CombinedHeapObjectIterator);
            CombinedHeapObjectIterator::ctor(
                heap_iterator,
                HeapProfiler::heap((*this).this_),
                HeapObjectIterator::kFilterUnreachable,
            );
            let _heap_iterator = rt::guard(heap_iterator);
            let mut heap_obj = CombinedHeapObjectIterator::Next(heap_iterator);
            while !heap_obj.is_null() {
                'next: {
                    if IsInaccessible(heap_obj) {
                        break 'next;
                    }
                    if IsFeedbackVector_Tagged_HeapObject(heap_obj) {
                        FeedbackVector::ClearSlots(
                            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FeedbackVector>(
                                heap_obj,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            HeapProfiler::isolate((*this).this_),
                        );
                    } else if IsJSTypedArray_Tagged_HeapObject(heap_obj)
                        && JSTypedArray::is_on_heap(
                            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSTypedArray>(
                                heap_obj,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        )
                    {
                        // Cannot call typed_array->GetBuffer() here directly because it may
                        // trigger GC. Defer that call by collecting the object in a vector.
                        vector_Handle_JSTypedArray::__Cr_push_back_T_780bf(
                            &raw mut on_heap_typed_arrays,
                            internal_handle_T_Isolate_ptr_72_3c72b::<JSTypedArray>(
                                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSTypedArray>(
                                    heap_obj,
                                    SourceLocation::CurrentIfDebug(),
                                ),
                                HeapProfiler::isolate((*this).this_),
                            ),
                        );
                    }
                }
                heap_obj = CombinedHeapObjectIterator::Next(heap_iterator);
            }
            for typed_array in rt::each(
                vector_Handle_JSTypedArray::begin(&raw mut on_heap_typed_arrays).__i_,
                vector_Handle_JSTypedArray::end(&raw mut on_heap_typed_arrays).__i_,
            ) {
                // Convert the on-heap typed array into off-heap typed array, so that
                // its ArrayBuffer becomes valid and can be returned in the result.
                JSTypedArray::GetBuffer(
                    (*typed_array).internal_op_arrow_const_e867b().op_arrow(),
                    HeapProfiler::isolate((*this).this_),
                );
            }
        }
        // We should return accurate information about live objects, so we need to
        // collect all garbage first.
        Heap::CollectAllAvailableGarbage(HeapProfiler::heap((*this).this_), garbage_collection_reason::kHeapProfiler);
        rt::local!(heap_iterator, CombinedHeapObjectIterator);
        CombinedHeapObjectIterator::ctor(
            heap_iterator,
            HeapProfiler::heap((*this).this_),
            HeapObjectIterator::kFilterUnreachable,
        );
        let _heap_iterator_2 = rt::guard(heap_iterator);
        let mut heap_obj = CombinedHeapObjectIterator::Next(heap_iterator);
        while !heap_obj.is_null() {
            'next: {
                if IsInaccessible(heap_obj) {
                    break 'next;
                }
                if !IsJSObject_Tagged_HeapObject(heap_obj) || IsJSExternalObject_Tagged_HeapObject(heap_obj) {
                    break 'next;
                }
                let mut v8_obj =
                    Utils::ToLocal_DirectHandle_JSObject(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSObject>(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSObject>(
                            heap_obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        HeapProfiler::isolate((*this).this_),
                    ));
                if !((**((*this).predicate as *const *const QueryObjectPredicate_vtable)).Filter)(
                    (*this).predicate,
                    rt::same_bytes(v8_obj),
                ) {
                    break 'next;
                }
                vector_Global_Object::emplace_back_Isolate_ptr_ref_T_1091(
                    (*this).objects,
                    &mut (HeapProfiler::isolate((*this).this_) as *mut Isolate),
                    &raw mut v8_obj,
                );
            }
            heap_obj = CombinedHeapObjectIterator::Next(heap_iterator);
        }
    }
}

/// A class which can notify the corresponding HeapProfiler when the embedder
/// heap moves its objects to different locations, so that heap snapshots can
/// generate consistent IDs for moved objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfilerNativeMoveListener_vtable {
    pub destroy: unsafe fn(*mut HeapProfilerNativeMoveListener),
    pub delete: unsafe fn(*mut HeapProfilerNativeMoveListener),
    pub StartListening: unsafe fn(*mut HeapProfilerNativeMoveListener),
    pub StopListening: unsafe fn(*mut HeapProfilerNativeMoveListener),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfilerNativeMoveListener {
    pub vptr: *const rt::Table,
    pub profiler_: *mut HeapProfiler,
}

pub static HeapProfilerNativeMoveListener_VTABLE: rt::Const<(rt::VTable<HeapProfilerNativeMoveListener_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapProfilerNativeMoveListener_vtable {
            destroy: HeapProfilerNativeMoveListener::dtor,
            delete: |p0| unsafe {
                HeapProfilerNativeMoveListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            StartListening: |p0| rt::pure_virtual(),
            StopListening: |p0| rt::pure_virtual(),
        },
    },));

impl HeapProfilerNativeMoveListener {
    #[inline]
    pub unsafe fn new(profiler: *mut HeapProfiler) -> Self {
        Self {
            vptr: &raw const HeapProfilerNativeMoveListener_VTABLE.0.0.slots as *const rt::Table,
            profiler_: profiler,
        }
    }

    /// The subclass's destructor implementation should stop listening.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfiler_vtable {
    pub AllocationEvent: unsafe fn(*mut HeapProfiler, usize, i32),
    pub MoveEvent: unsafe fn(*mut HeapProfiler, usize, usize, i32),
    pub UpdateObjectSizeEvent: unsafe fn(*mut HeapProfiler, usize, i32),
    pub destroy: unsafe fn(*mut HeapProfiler),
    pub delete: unsafe fn(*mut HeapProfiler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfiler {
    pub base: HeapObjectAllocationTracker,
    /// Mapping from HeapObject addresses to objects' uids.
    pub ids_: unique_ptr_HeapObjectsMap,
    pub snapshots_: vector_unique_ptr_HeapSnapshot,
    pub names_: unique_ptr_StringsStorage,
    pub allocation_tracker_: unique_ptr_AllocationTracker,
    pub is_tracking_object_moves_: bool,
    pub is_taking_snapshot_: bool,
    pub profiler_mutex_: Mutex,
    pub sampling_heap_profiler_: unique_ptr_SamplingHeapProfiler,
    pub build_embedder_graph_callbacks_: __Cr_vector_pair_fn_void_ptr_44f57,
    pub get_detachedness_callback_: __Cr_pair_fn_void_ptr_6cd87,
    pub native_move_listener_: unique_ptr_HeapProfilerNativeMoveListener,
}

pub static HeapProfiler_VTABLE: rt::Const<(rt::VTable<HeapProfiler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapProfiler_vtable {
        AllocationEvent: HeapProfiler::AllocationEvent,
        MoveEvent: |p0, p1, p2, p3| unsafe {
            HeapObjectAllocationTracker::MoveEvent(p0 as *mut HeapObjectAllocationTracker, p1, p2, p3)
        },
        UpdateObjectSizeEvent: HeapProfiler::UpdateObjectSizeEvent,
        destroy: HeapProfiler::dtor,
        delete: |p0| unsafe {
            HeapProfiler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl HeapProfiler {
    #[inline]
    pub unsafe fn is_sampling_allocations(this: *mut Self) -> bool { (*this).sampling_heap_profiler_.to_bool() }

    #[inline]
    pub unsafe fn allocation_tracker(this: *const Self) -> *mut AllocationTracker { (*this).allocation_tracker_.get() }

    #[inline]
    pub unsafe fn heap_object_map(this: *const Self) -> *mut HeapObjectsMap { (*this).ids_.get() }

    #[inline]
    pub unsafe fn names(this: *const Self) -> *mut StringsStorage { (*this).names_.get() }

    #[inline]
    pub unsafe fn HasBuildEmbedderGraphCallback(this: *const Self) -> bool {
        !__Cr_vector_pair_fn_void_ptr_44f57::empty(&raw const (*this).build_embedder_graph_callbacks_)
    }

    #[inline]
    pub unsafe fn HasGetDetachednessCallback(this: *const Self) -> bool {
        !(*this).get_detachedness_callback_.first.is_none()
    }

    #[inline]
    pub unsafe fn is_tracking_object_moves(this: *const Self) -> bool { (*this).is_tracking_object_moves_ }

    #[inline]
    pub unsafe fn set_native_move_listener(this: *mut Self, mut listener: unique_ptr_HeapProfilerNativeMoveListener) {
        let _listener = rt::guard(&raw mut listener);
        unique_ptr_HeapProfilerNativeMoveListener::op_assign_unique_ptr_HeapProfilerNativeMoveListener_ref(
            &raw mut (*this).native_move_listener_,
            &raw mut listener,
        );
        if Self::is_tracking_object_moves(this) && (*this).native_move_listener_.to_bool() {
            let this_1 = (*this).native_move_listener_.op_arrow();
            MoveListenerImpl::StartListening(this_1 as *mut MoveListenerImpl);
        }
    }
}
