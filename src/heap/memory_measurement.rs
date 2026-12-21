// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-measurement-inl.h, src/heap/memory-measurement.cc, src/heap/memory-measurement.h

use std::ptr;
use crate::instance_types;
use crate::include::{v8_isolate, v8_object, v8_statistics};
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_local_handle::{Local, LocalVector};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{Task, TaskPriority, TaskRunner};
use crate::include::v8_promise::PromiseResolver;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{MeasureMemoryDelegateResult, MeasureMemoryExecution, MeasureMemoryMode};
use crate::lib::functional::function_6;
use crate::lib::list::{list, ne};
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_32_VALUE, SOURCE_LOCATION_IMPL_436_VALUE, SOURCE_LOCATION_IMPL_872_VALUE, source_location,
};
use crate::lib::span::span;
use crate::lib::unordered_map::{UnorderedMapUsizeUsize, eq_hash_const_iterator};
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::vector::{VectorJSObjectHandle, VectorNativeContext, vector};
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::base::flags::GCFlags;
use crate::src::base::logging::check;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason, GarbageCollector, NewJSObjectType,
    PtrComprCageBase,
};
use crate::src::copies::lib::memory::make_unique_measure_memory_delegate;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::GCFlag;
use crate::src::heap::marking_worklist::MarkingWorklists;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, WeakFixedArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::is_external_string;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::{Map, is_meta_map};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_null_object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::{ExternalString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, make_weak};
use crate::src::tasks::cancelable_task::CancelableTask;
use crate::src::tasks::task_utils::make_cancelable_task;
use crate::src::wasm::wasm_engine::{
    get_wasm_code_manager, get_wasm_engine, get_wasm_import_wrapper_cache, get_wasm_stack_entry_wrapper_cache,
};
use crate::src::wasm::wasm_objects::WasmCustomMap;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_wasm_custom_map_heap_object};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurement {
    pub received: list<MemoryMeasurementRequest, allocator<MemoryMeasurementRequest>>,
    pub processing: list<MemoryMeasurementRequest, allocator<MemoryMeasurementRequest>>,
    pub done: list<MemoryMeasurementRequest, allocator<MemoryMeasurementRequest>>,
    pub isolate: Ptr<Isolate>,
    pub task_runner: shared_ptr<TaskRunner>,
    pub reporting_task_pending: bool,
    pub delayed_gc_task_pending: bool,
    pub eager_gc_task_pending: bool,
    pub random_number_generator: RandomNumberGenerator,
}

impl MemoryMeasurement {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.task_runner.destroy();
        self.done.destroy::<()>();
        self.processing.destroy::<()>();
        self.received.destroy::<()>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementRequest {
    pub delegate:
        unique_ptr<v8_statistics::MeasureMemoryDelegate, default_delete<v8_statistics::MeasureMemoryDelegate>>,
    pub contexts: Handle_2<WeakFixedArray>,
    pub sizes: vector<usize, allocator<usize>>,
    pub shared: usize,
    pub wasm_code: usize,
    pub wasm_metadata: usize,
    pub timer: ElapsedTimer,
}

impl rt::Destroy for MemoryMeasurementRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryMeasurementRequest) { MemoryMeasurementRequest::destroy(&*this) }
}

impl MemoryMeasurement {
    pub const GC_TASK_DELAY_IN_SECONDS: i32 = 10;
}

impl MemoryMeasurementRequest {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            delegate: unique_ptr::new_move(other.delegate.p()),
            contexts: other.contexts,
            sizes: vector::new_move(other.sizes.p()),
            shared: other.shared,
            wasm_code: other.wasm_code,
            wasm_metadata: other.wasm_metadata,
            timer: other.timer,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.sizes.destroy();
        self.delegate.destroy::<(), (), (), ()>();
    }
}

rt::forward!(MemoryMeasurementRequest as NewWithZone<Ptr<MemoryMeasurementRequest>, false, (), (), (), false>: new(other: Ptr<MemoryMeasurementRequest>) -> Self = Self::new_move);

/// Infers the native context for some of the heap objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextInferrer {
    pub _empty: u8,
}

/// Maintains mapping from native contexts to their sizes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextStats {
    pub size_by_context: UnorderedMapUsizeUsize,
}

impl NativeContextStats {
    #[inline]
    pub unsafe fn new() -> Self { Self { size_by_context: UnorderedMapUsizeUsize::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.size_by_context.destroy_2(); }

    #[inline]
    pub unsafe fn get(&self, context: usize) -> usize {
        let it = self.size_by_context.find(context.p());
        if eq_hash_const_iterator(it, self.size_by_context.end()) {
            return 0;
        }
        it.second
    }
}

impl rt::Destroy for NativeContextStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeContextStats) { NativeContextStats::destroy(&*this) }
}

impl NativeContextInferrer {
    // Include the non-inl header before the rest of the headers.

    /// The native_context parameter is both the input and output parameter.
    /// It should be initialized to the context that will be used for the object
    /// if the inference is not successful. The function performs more work if the
    /// context is the shared context.
    #[inline(always)]
    pub unsafe fn infer(
        &self,
        cage_base: PtrComprCageBase,
        map: Tagged<Map>,
        object: TaggedHeapObject,
        native_context: Ptr<usize>,
    ) -> bool {
        let meta_map = map.map();
        if !is_meta_map(meta_map) {
            rt::dcheck!(is_wasm_custom_map_heap_object(map.base));
            *native_context.m() =
                cast::<WasmCustomMap, Map, _, Tagged<WasmCustomMap>>(map).native_context_for_wrapper().base.base.ptr();
            return true;
        }
        let maybe_native_context = meta_map.raw_native_context_or_null();
        *native_context.m() = maybe_native_context.ptr();
        // The value might be equal to Smi::uninitialized_deserialization_value()
        // during NativeContext deserialization.
        !is_smi_object(maybe_native_context) && !is_null_object(maybe_native_context)
    }
}

impl NativeContextStats {
    #[inline(always)]
    pub unsafe fn has_external_bytes(&self, map: Tagged<Map>) -> bool {
        let instance_type = map.instance_type();
        instance_type == instance_types::JS_ARRAY_BUFFER_TYPE || is_external_string(instance_type)
    }

    #[inline(always)]
    pub unsafe fn increment_size(&self, context: usize, map: Tagged<Map>, object: TaggedHeapObject, size: usize) {
        let p = self.size_by_context.index_copy_2(context.p());
        *p.m() = (*p).wrapping_add(size);
        if self.has_external_bytes(map) {
            self.increment_external_size(context, map, object);
        }
    }
}

/// Must only be used from stack.
///
/// TODO(374253377): This should be implemented purely on the public API and move
/// to d8. There's no reason V8 would need to provide a default delegate on its
/// API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementResultBuilder {
    pub isolate: Ptr<Isolate>,
    pub factory: Ptr<Factory>,
    pub result: Handle_2<JSObject>,
    pub other: VectorJSObjectHandle,
    pub detailed: bool,
}

impl MemoryMeasurementResultBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { self.other.destroy(); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<v8_isolate::Isolate>) -> Self {
        let mut this = Self {
            isolate: isolate.cast(),
            factory: Ptr::null(),
            result: rt::room!(Handle_2<JSObject>),
            other: rt::room!(VectorJSObjectHandle),
            detailed: false,
        };
        this.factory = this.isolate.factory();
        this.result = Handle_2::<JSObject>::new();
        this.other = VectorJSObjectHandle::new();
        this.detailed = false;
        this.result = this.new_js_object();
        this
    }

    #[inline]
    pub unsafe fn add_total(&self, estimate: usize, lower_bound: usize, upper_bound: usize) {
        self.add_property(
            DirectHandle::from_handle(self.result),
            DirectHandle::from_handle_internalized_string(self.factory.total_string()),
            DirectHandle::from_handle_js_object(self.new_result(estimate, lower_bound, upper_bound)),
        );
    }

    #[inline]
    pub unsafe fn add_current(&self, estimate: usize, lower_bound: usize, upper_bound: usize) {
        self.m().detailed = true;
        self.add_property(
            DirectHandle::from_handle(self.result),
            DirectHandle::from_handle_internalized_string(self.factory.current_string()),
            DirectHandle::from_handle_js_object(self.new_result(estimate, lower_bound, upper_bound)),
        );
    }

    #[inline]
    pub unsafe fn add_other(&self, estimate: usize, lower_bound: usize, upper_bound: usize) {
        self.m().detailed = true;
        self.other.push_back_move(self.new_result(estimate, lower_bound, upper_bound));
    }

    #[inline]
    pub unsafe fn add_wasm(&self, code: usize, metadata: usize) {
        let wasm = <DirectHandle<JSObject>>::from_handle(self.new_js_object());
        self.add_property(
            wasm,
            DirectHandle::from_handle(self.factory.new_string_from_ascii_checked(c"code".p(), AllocationType::Young)),
            self.new_number(code),
        );
        self.add_property(
            wasm,
            DirectHandle::from_handle(
                self.factory.new_string_from_ascii_checked(c"metadata".p(), AllocationType::Young),
            ),
            self.new_number(metadata),
        );
        self.add_property(
            DirectHandle::from_handle(self.result),
            DirectHandle::from_handle(
                self.factory.new_string_from_ascii_checked(c"WebAssembly".p(), AllocationType::Young),
            ),
            DirectHandle::from_direct_handle_js_object(wasm),
        );
    }

    #[inline]
    pub unsafe fn build(&self) -> DirectHandle<JSObject> {
        if self.detailed {
            let length = self.other.size() as u32;
            let other = <DirectHandle<FixedArray>>::from_handle(self.factory.new_fixed_array(
                length,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            for i in 0..length {
                other.set_value(
                    i,
                    TaggedObject::from_tagged_impl((*self.other.index_mut(i as usize)).deref().base.base),
                    DEFAULT_MODE,
                );
            }
            self.add_property(
                DirectHandle::from_handle(self.result),
                DirectHandle::from_handle_internalized_string(self.factory.other_string()),
                DirectHandle::from_handle_js_array(self.factory.new_js_array_with_elements(
                    DirectHandle::from_direct_handle_fixed_array(other),
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    AllocationType::Young,
                )),
            );
        }
        DirectHandle::from_handle(self.result)
    }

    #[inline]
    pub unsafe fn new_result(&self, estimate: usize, lower_bound: usize, upper_bound: usize) -> Handle_2<JSObject> {
        let result = self.new_js_object();
        let estimate_obj = self.new_number(estimate);
        self.add_property(
            DirectHandle::from_handle(result),
            DirectHandle::from_handle_internalized_string(self.factory.js_memory_estimate_string()),
            estimate_obj,
        );
        let range = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_array(
            self.new_range(lower_bound, upper_bound),
        );
        self.add_property(
            DirectHandle::from_handle(result),
            DirectHandle::from_handle_internalized_string(self.factory.js_memory_range_string()),
            range,
        );
        result
    }

    #[inline]
    pub unsafe fn new_number(&self, value: usize) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_number(self.factory.new_number_from_size(value))
    }

    #[inline]
    pub unsafe fn new_js_object(&self) -> Handle_2<JSObject> {
        self.factory.new_js_object(
            DirectHandle::from_handle(self.isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    #[inline]
    pub unsafe fn new_range(&self, lower_bound: usize, upper_bound: usize) -> DirectHandle<JSArray> {
        let lower = self.new_number(lower_bound);
        let upper = self.new_number(upper_bound);
        let elements = <DirectHandle<FixedArray>>::from_handle(self.factory.new_fixed_array(
            2,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        elements.set_value(0, lower.deref_object(), DEFAULT_MODE);
        elements.set_value(1, upper.deref_object(), DEFAULT_MODE);
        DirectHandle::from_handle(self.factory.new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(elements),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ))
    }

    #[inline]
    pub unsafe fn add_property(
        &self,
        object: DirectHandle<JSObject>,
        name: DirectHandle<String>,
        value: DirectHandle<Object, Handle<Object>>,
    ) {
        JSObject::add_property(self.isolate, object, DirectHandle::from_direct_handle(name), value, NONE);
    }
}

impl rt::Destroy for MemoryMeasurementResultBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryMeasurementResultBuilder) { MemoryMeasurementResultBuilder::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegate {
    pub base: v8_statistics::MeasureMemoryDelegate,
    pub isolate: Ptr<v8_isolate::Isolate>,
    pub context: Global<Context>,
    pub promise: Global<PromiseResolver>,
    pub mode: MeasureMemoryMode,
}

rt::derives!(MeasureMemoryDelegate, base: v8_statistics::MeasureMemoryDelegate);

impl MeasureMemoryDelegate {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MeasureMemoryDelegateVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MEASURE_MEMORY_DELEGATE_VTABLE));
        self.promise.destroy();
        self.context.destroy();
        v8_statistics::MeasureMemoryDelegate::destroy(self);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegateVtable {
    pub destroy: unsafe fn(*mut MeasureMemoryDelegate),
    pub delete: unsafe fn(*mut MeasureMemoryDelegate),
    pub should_measure: unsafe fn(*mut MeasureMemoryDelegate, usize) -> bool,
    pub measurement_complete: unsafe fn(*mut MeasureMemoryDelegate, MeasureMemoryDelegateResult),
}

#[cfg(not(feature = "libv8.so"))]
pub static MEASURE_MEMORY_DELEGATE_VTABLE: rt::Const<(rt::VTable<MeasureMemoryDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MeasureMemoryDelegateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            should_measure: |p0, p1| unsafe { (*p0).should_measure(rt::same_bytes(p1)) },
            measurement_complete: |p0, p1| unsafe { (*p0).measurement_complete(p1) },
        },
    },));

impl MeasureMemoryDelegate {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        context: Local<Context>,
        promise: Local<PromiseResolver>,
        mode: MeasureMemoryMode,
    ) {
        *self.p().cast::<v8_statistics::MeasureMemoryDelegate>().m() = v8_statistics::MeasureMemoryDelegate::new();
        self.m().vptr = Ptr::new(rt::table!(MEASURE_MEMORY_DELEGATE_VTABLE));
        self.m().isolate = isolate;
        self.m().context = Global::with_isolate(self.isolate, context);
        self.m().promise = Global::with_isolate(self.isolate, promise);
        self.m().mode = mode;
    }

    /// v8::MeasureMemoryDelegate overrides:
    pub unsafe fn should_measure(&self, other_context: Local<Context>) -> bool {
        self.context.get(self.isolate).get_security_token().eq(Ptr::to(&mut other_context.get_security_token()))
    }

    pub unsafe fn measurement_complete(&self, result: MeasureMemoryDelegateResult) {
        let shared_size = result.unattributed_size_in_bytes;
        let wasm_code = result.wasm_code_size_in_bytes;
        let wasm_metadata = result.wasm_metadata_size_in_bytes;
        let v8_context = self.context.get(self.isolate);
        rt::object!(scope = ContextScope::construct(v8_context));
        let mut total_size: usize = 0;
        let mut current_size: usize = 0;
        // DCHECK_EQ(result.contexts.size(), result.sizes_in_bytes.size());
        for i in 0..result.contexts.size() {
            total_size = total_size.wrapping_add(*result.sizes_in_bytes.index(i));
            if self.context.eq_local(result.contexts.index(i)) {
                current_size = *result.sizes_in_bytes.index(i);
            }
        }
        rt::scoped!(MemoryMeasurementResultBuilder, result_builder = MemoryMeasurementResultBuilder::new(self.isolate));
        result_builder.add_total(total_size, total_size, total_size.wrapping_add(shared_size));
        if wasm_code > 0 || wasm_metadata > 0 {
            result_builder.add_wasm(wasm_code, wasm_metadata);
        }
        if matches!(self.mode, MeasureMemoryMode::Detailed) {
            result_builder.add_current(current_size, current_size, current_size.wrapping_add(shared_size));
            let mut i: usize = 0;
            while i < result.contexts.size() {
                if self.context.ne_local(result.contexts.index(i)) {
                    let other_size = *result.sizes_in_bytes.index(i);
                    result_builder.add_other(other_size, other_size, other_size.wrapping_add(shared_size));
                }
                i += 1;
            }
        }
        let v8_result =
            to_api_handle::<v8_object::Object>(DirectHandle::from_direct_handle_js_object(result_builder.build()));
        let v8_promise = self.promise.get(self.isolate);
        if v8_promise.resolve(v8_context, Local::from_local_object(v8_result)).is_nothing() {
            check!(
                self.isolate.cast::<Isolate>().is_execution_terminating(),
                c"reinterpret_cast<Isolate*>(isolate_)->is_execution_terminating()"
            );
        }
    }
}

impl MemoryMeasurement {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.received.construct();
        self.processing.construct();
        self.done.construct();
        self.m().isolate = isolate;
        self.m().task_runner = isolate.heap_mut().get_foreground_task_runner(TaskPriority::UserBlocking);
        self.m().reporting_task_pending = false;
        self.m().delayed_gc_task_pending = false;
        self.m().eager_gc_task_pending = false;
        self.random_number_generator.construct();
        if V8_FLAGS.random_seed.to_value() != 0 {
            self.random_number_generator.set_seed(V8_FLAGS.random_seed.to_value() as isize);
        }
    }

    pub unsafe fn enqueue_request(
        &self,
        mut delegate: unique_ptr<
            v8_statistics::MeasureMemoryDelegate,
            default_delete<v8_statistics::MeasureMemoryDelegate>,
        >,
        execution: MeasureMemoryExecution,
        contexts: Ptr<VectorNativeContext>,
    ) -> bool {
        let _delegate = rt::guard(delegate.p());
        let length = contexts.size() as u32;
        let weak_contexts = <DirectHandle<WeakFixedArray>>::from_handle(
            self.isolate.factory().new_weak_fixed_array(length, AllocationType::Young),
        );
        for i in 0..length {
            weak_contexts.set_value(
                i,
                TaggedUnion::from_tagged_weak(make_weak((*contexts.index(i as usize)).deref())),
                DEFAULT_MODE,
            );
        }
        let global_weak_contexts = self.isolate.global_handles().create(weak_contexts.deref());
        // contexts
        // sizes
        // shared
        // wasm_code
        // wasm_metadata
        rt::scoped!(
            MemoryMeasurementRequest,
            request = MemoryMeasurementRequest {
                delegate: unique_ptr::new_move(/* delegate */ delegate.p()),
                contexts: global_weak_contexts,
                sizes: vector::<usize, allocator<usize>>::with_n(length as usize),
                shared: 0,
                wasm_code: 0,
                wasm_metadata: 0,
                timer: ElapsedTimer::new()
            }
        ); // timer
        request.timer.start();
        self.received.push_back(request.p());
        self.schedule_gc_task(execution);
        true
    }

    pub unsafe fn start_processing(&self, ret: Ptr<vector<usize, allocator<usize>>>) {
        if self.received.empty() {
            *ret.m() = vector::new();
            return;
        }
        rt::scoped!(UnorderedSetUsize, unique_contexts = UnorderedSetUsize::new());
        // DCHECK(processing.empty());
        self.processing.assign_move(self.received.p());
        let begin = self.processing.begin_mut();
        let end = self.processing.end_mut();
        while ne(begin, end) {
            let request = begin.deref();
            let contexts = <DirectHandle<WeakFixedArray>>::from_handle(request.contexts);
            let contexts_len = *Ptr::to(&mut contexts.ulength()).value_move();
            for i in 0..contexts_len {
                let mut context = TaggedHeapObject::new();
                if contexts.get(i).get_heap_object_with_result_weak(context.p()) {
                    unique_contexts.insert(Ptr::to(&mut context.base.ptr()));
                }
            }
            begin.inc();
        }
        *ret.m() = vector::with_first_first_2(unique_contexts.begin_mut(), unique_contexts.end_mut());
    }

    pub unsafe fn finish_processing(&self, stats: Ptr<NativeContextStats>) {
        if self.processing.empty() {
            return;
        }
        let shared = stats.get(MarkingWorklists::SHARED_CONTEXT);
        let wasm_code = get_wasm_code_manager().committed_code_space();
        let wasm_metadata = get_wasm_engine()
            .estimate_current_memory_consumption()
            .wrapping_add(get_wasm_import_wrapper_cache().estimate_current_memory_consumption())
            .wrapping_add(get_wasm_stack_entry_wrapper_cache().estimate_current_memory_consumption());
        while !self.processing.empty() {
            rt::scoped!(
                MemoryMeasurementRequest,
                request = MemoryMeasurementRequest::new_move(self.processing.front_mut())
            );
            self.processing.pop_front();
            let length = request.sizes.size() as u32;
            for i in 0..length {
                let mut context = TaggedHeapObject::new();
                if !request.contexts.get(i).get_heap_object_with_result_weak(context.p()) {
                    continue;
                }
                *request.sizes.index_mut(i as usize).m() = stats.get(context.base.ptr());
            }
            request.shared = shared;
            request.wasm_code = wasm_code;
            request.wasm_metadata = wasm_metadata;
            self.done.push_back(request.p());
        }
        self.schedule_reporting_task();
    }

    pub unsafe fn schedule_reporting_task(&self) {
        if self.reporting_task_pending {
            return;
        }
        self.m().reporting_task_pending = true;
        self.task_runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_cancelable_task(Ptr::to(
                &mut rt::scoped(make_cancelable_task(
                    self.isolate,
                    Ptr::to(
                        &mut rt::scoped::<function_6>(rt::function!(move || {
                            self.m().reporting_task_pending = false;
                            self.report_results();
                        }))
                        .0,
                    ),
                ))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_872_VALUE.p() }),
        );
    }

    pub unsafe fn is_gc_task_pending(&self, execution: MeasureMemoryExecution) -> bool {
        rt::dcheck!(matches!(execution, MeasureMemoryExecution::Eager | MeasureMemoryExecution::Default));
        if matches!(execution, MeasureMemoryExecution::Eager) {
            self.eager_gc_task_pending
        } else {
            self.delayed_gc_task_pending
        }
    }

    pub unsafe fn set_gc_task_pending(&self, execution: MeasureMemoryExecution) {
        rt::dcheck!(matches!(execution, MeasureMemoryExecution::Eager | MeasureMemoryExecution::Default));
        if matches!(execution, MeasureMemoryExecution::Eager) {
            self.m().eager_gc_task_pending = true;
        } else {
            self.m().delayed_gc_task_pending = true;
        }
    }

    pub unsafe fn set_gc_task_done(&self, execution: MeasureMemoryExecution) {
        rt::dcheck!(matches!(execution, MeasureMemoryExecution::Eager | MeasureMemoryExecution::Default));
        if matches!(execution, MeasureMemoryExecution::Eager) {
            self.m().eager_gc_task_pending = false;
        } else {
            self.m().delayed_gc_task_pending = false;
        }
    }

    pub unsafe fn schedule_gc_task(&self, execution: MeasureMemoryExecution) {
        if matches!(execution, MeasureMemoryExecution::Lazy) {
            return;
        }
        if self.is_gc_task_pending(execution) {
            return;
        }
        self.set_gc_task_pending(execution);
        rt::scoped!(unique_ptr<CancelableTask, default_delete<CancelableTask>>, task = make_cancelable_task(self.isolate, Ptr::to(&mut rt::scoped::<function_6>(rt::function!(move || {
            self.set_gc_task_done(execution);
            if self.received.empty() {
                return;
            }
            let heap = self.isolate.heap_mut();
            if V8_FLAGS.incremental_marking.to_value() {
                if heap.incremental_marking().is_stopped() {
                    heap.start_incremental_marking(GCFlags::from_flag_gc_flag(GCFlag::NoFlags), GarbageCollectionReason::MeasureMemory, NO_GC_CALLBACK_FLAGS, GarbageCollector::MARK_COMPACTOR, c"missing reason".p());
                } else {
                    if matches!(execution, MeasureMemoryExecution::Eager) {
                        heap.finalize_incremental_marking_atomically(GarbageCollectionReason::MeasureMemory);
                    }
                    self.schedule_gc_task(execution);
                }
            } else {
                heap.collect_garbage(AllocationSpace::OLD_SPACE, GarbageCollectionReason::MeasureMemory, NO_GC_CALLBACK_FLAGS, PerformHeapLimitCheck::new(true), PerformIneffectiveMarkCompactCheck::new(true));
            }
        })).0)));
        if matches!(execution, MeasureMemoryExecution::Eager) {
            self.task_runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_cancelable_task(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_32_VALUE.p() }),
            );
        } else {
            self.task_runner.post_delayed_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_cancelable_task(task.p()),
                self.next_gc_task_delay_in_seconds() as f64,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_436_VALUE.p() }),
            );
        }
    }

    pub unsafe fn next_gc_task_delay_in_seconds(&self) -> i32 {
        Self::GC_TASK_DELAY_IN_SECONDS
            .wrapping_add(self.random_number_generator.next_int_with_max(Self::GC_TASK_DELAY_IN_SECONDS))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn report_results(&self) {
        while !self.done.empty() && !self.isolate.is_execution_terminating() {
            rt::scoped!(MemoryMeasurementRequest, request = MemoryMeasurementRequest::new_move(self.done.front_mut()));
            self.done.pop_front();
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
            rt::scoped!(LocalVector<Context>, contexts = LocalVector::<Context>::new(self.isolate.cast()));
            rt::scoped!(vector<usize, allocator<usize>>, size_in_bytes = vector::<usize, allocator<usize>>::new());
            let contexts_len = *Ptr::to(&mut request.contexts.ulength()).value_move();
            // DCHECK_EQ(request.sizes.size(), contexts_len);
            for i in 0..contexts_len {
                let mut raw_context = TaggedHeapObject::new();
                if !request.contexts.get(i).get_heap_object_with_result_weak(raw_context.p()) {
                    continue;
                }
                let context = Utils::convert::<_, Context>(
                    direct_handle_tagged::<HeapObject, _, Handle_2<HeapObject>>(raw_context, self.isolate),
                );
                contexts.push_back(context);
                size_in_bytes.push_back_copy_usize_2(*request.sizes.index_mut(i as usize));
            }
            request.delegate.dyn_measurement_complete(MeasureMemoryDelegateResult {
                contexts: Ptr::to(&mut span::<Local<Context>>::from_value_context(contexts.p())),
                sizes_in_bytes: Ptr::to(&mut span::from_value_vector_ref(size_in_bytes.p())),
                unattributed_size_in_bytes: request.shared,
                wasm_code_size_in_bytes: request.wasm_code,
                wasm_metadata_size_in_bytes: request.wasm_metadata,
            });
            self.isolate
                .counters()
                .measure_memory_delay_ms()
                .add_sample(request.timer.elapsed().in_milliseconds() as i32);
        }
    }

    pub unsafe fn default_delegate(
        isolate: Ptr<v8_isolate::Isolate>,
        context: Local<Context>,
        promise: Local<PromiseResolver>,
        mode: MeasureMemoryMode,
    ) -> unique_ptr<v8_statistics::MeasureMemoryDelegate, default_delete<v8_statistics::MeasureMemoryDelegate>> {
        unique_ptr::<v8_statistics::MeasureMemoryDelegate, default_delete<v8_statistics::MeasureMemoryDelegate>>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_unique_measure_memory_delegate(isolate, context, promise, mode)).0))
    }
}

impl NativeContextStats {
    pub unsafe fn clear(&self) { self.size_by_context.clear_2(); }

    pub unsafe fn merge(&self, other: Ptr<Self>) {
        let begin = other.size_by_context.begin();
        let end = other.size_by_context.end();
        while !eq_hash_const_iterator(begin, end) {
            let it = begin.deref();
            let v = it.second;
            let p = self.size_by_context.index_copy_2(it.first.p());
            *p.m() = (*p).wrapping_add(v);
            begin.inc();
        }
    }

    pub unsafe fn increment_external_size(&self, context: usize, map: Tagged<Map>, object: TaggedHeapObject) {
        let instance_type = map.instance_type();
        let mut external_size: usize = 0;
        if instance_type == instance_types::JS_ARRAY_BUFFER_TYPE {
            let js_array_buffer = cast::<JSArrayBuffer, HeapObject, _, Tagged<JSArrayBuffer>>(object);
            if !*js_array_buffer.is_shared().to_ref() {
                // Reading the JS-visible byte length of a non-shared ArrayBuffer during
                // concurrent marking can cause a data race because the main thread may
                // update it concurrently (e.g. when materializing an on-heap TypedArray's
                // buffer, detaching, or resizing a RAB). Instead, we use the atomically
                // updated accounting length from the extension.
                let ext = js_array_buffer.extension();
                if !ext.is_null() {
                    external_size = ext.accounting_length();
                }
            } else {
                // For SharedArrayBuffers, accounting_length() is always 0 (see
                // BackingStore::per_isolate_accounting_length()), so use get_byte_length().
                external_size = js_array_buffer.get_byte_length();
            }
        } else {
            rt::dcheck!(is_external_string(instance_type));
            external_size =
                cast::<ExternalString, HeapObject, _, Tagged<ExternalString>>(object).external_payload_size() as usize;
        }
        let p = self.size_by_context.index_copy_2(context.p());
        *p.m() = (*p).wrapping_add(external_size);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/memory_measurement.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
