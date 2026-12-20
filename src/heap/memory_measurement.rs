// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-measurement-inl.h, src/heap/memory-measurement.cc, src/heap/memory-measurement.h

use crate::instance_types;
use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::include::{v8_isolate, v8_object, v8_statistics};
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_local_handle::{Local, LocalVector};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{TaskPriority, TaskRunner};
use crate::include::v8_promise::PromiseResolver;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{MeasureMemoryDelegateResult, MeasureMemoryExecution, MeasureMemoryMode};
use crate::include::v8_value::Value;
use crate::lib::functional::function_6;
use crate::lib::hash_table::{HashConstIteratorUsizeHashNodePtr, HashNodeUsizeUsize, __hash_const_iterator, __hash_node};
use crate::lib::list::{ListMemoryMeasurementRequest, __list_iterator, ne};
use crate::lib::memory::{
    UniquePtrCancelableTask, UniquePtrMeasureMemoryDelegate, UniquePtrMeasureMemoryDelegate_2, UniquePtrTask,
    shared_ptr,
};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_103_VALUE, SOURCE_LOCATION_IMPL_135_VALUE, SOURCE_LOCATION_IMPL_238_VALUE, source_location,
};
use crate::lib::span::{SpanContext, span};
use crate::lib::unordered_map::{UnorderedMapUsizeUsize, __hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::vector::{VectorElementOfImplCorpusTypeAllocator, VectorJSObjectHandleAllocator, VectorNativeContext};
use crate::opaque::{HeapObjectSizeTag, PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag, SharedFlagTag};
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::base::flags::Flags;
use crate::src::base::logging::check;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason, GarbageCollector, NewJSObjectType,
    PtrComprCageBase,
};
use crate::src::copies::lib::memory::make_unique_measure_memory_delegate;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::marking_worklist::MarkingWorklists;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::is_external_string;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::{Map, is_meta_map};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_null_object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::{ExternalString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedObject, make_weak};
use crate::src::objects::union::UnionHeapObject;
use crate::src::tasks::task_utils::make_cancelable_task;
use crate::src::wasm::wasm_code_manager::WasmCodeManager;
use crate::src::wasm::wasm_engine::{
    WasmEngine, get_wasm_code_manager, get_wasm_engine, get_wasm_import_wrapper_cache,
    get_wasm_stack_entry_wrapper_cache,
};
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_objects::WasmCustomMap;
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurement {
    pub received: ListMemoryMeasurementRequest,
    pub processing: ListMemoryMeasurementRequest,
    pub done: ListMemoryMeasurementRequest,
    pub isolate: *mut Isolate,
    pub task_runner: shared_ptr<TaskRunner>,
    pub reporting_task_pending: bool,
    pub delayed_gc_task_pending: bool,
    pub eager_gc_task_pending: bool,
    pub random_number_generator: RandomNumberGenerator,
}

impl MemoryMeasurement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).task_runner);
        ListMemoryMeasurementRequest::destroy_2(&raw mut (*this).done);
        ListMemoryMeasurementRequest::destroy_2(&raw mut (*this).processing);
        ListMemoryMeasurementRequest::destroy_2(&raw mut (*this).received);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MemoryMeasurement {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MemoryMeasurement::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementRequest {
    pub delegate: UniquePtrMeasureMemoryDelegate,
    pub contexts: Handle<WeakFixedArray>,
    pub sizes: VectorElementOfImplCorpusTypeAllocator,
    pub shared: usize,
    pub wasm_code: usize,
    pub wasm_metadata: usize,
    pub timer: ElapsedTimer,
}

impl rt::Destroy for MemoryMeasurementRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryMeasurementRequest) { MemoryMeasurementRequest::destroy(this) }
}

impl MemoryMeasurement {
    pub const GC_TASK_DELAY_IN_SECONDS: i32 = 10;
}

impl MemoryMeasurementRequest {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            delegate: UniquePtrMeasureMemoryDelegate::new_move(&raw mut (*p1).delegate),
            contexts: (*p1).contexts,
            sizes: VectorElementOfImplCorpusTypeAllocator::new_move(&raw mut (*p1).sizes),
            shared: (*p1).shared,
            wasm_code: (*p1).wasm_code,
            wasm_metadata: (*p1).wasm_metadata,
            timer: (*p1).timer,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).sizes);
        UniquePtrMeasureMemoryDelegate::destroy::<(), (), ()>(&raw mut (*this).delegate);
    }
}

impl New<*mut MemoryMeasurementRequest, false, (), (), (), false> for MemoryMeasurementRequest {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { MemoryMeasurementRequest::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for MemoryMeasurementRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MemoryMeasurementRequest::destroy(this) }
}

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
    pub unsafe fn destroy(this: *mut Self) { UnorderedMapUsizeUsize::destroy(&raw mut (*this).size_by_context); }

    #[inline]
    pub unsafe fn get(this: *const Self, context: usize) -> usize {
        let it = UnorderedMapUsizeUsize::find_const(&raw const (*this).size_by_context, &raw const context);
        if eq_hash_const_iterator::<usize, usize>(
            it,
            UnorderedMapUsizeUsize::end_const(&raw const (*this).size_by_context),
        ) {
            return 0;
        }
        (*it.arrow()).second
    }
}

impl rt::Destroy for NativeContextStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeContextStats) { NativeContextStats::destroy(this) }
}

impl NativeContextInferrer {
    // Include the non-inl header before the rest of the headers.

    /// The native_context parameter is both the input and output parameter.
    /// It should be initialized to the context that will be used for the object
    /// if the inference is not successful. The function performs more work if the
    /// context is the shared context.
    #[inline(always)]
    pub unsafe fn infer(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        map: Tagged<Map>,
        object: TaggedHeapObject,
        native_context: *mut usize,
    ) -> bool {
        let meta_map = HeapObject::map(map.arrow() as *const HeapObject);
        if !is_meta_map(meta_map) {
            *native_context = WasmCustomMap::native_context_for_wrapper(
                cast::<Tagged<Map>, Tagged<WasmCustomMap>, WasmCustomMap, Map>(map).arrow(),
            )
            .base
            .base
            .ptr();
            return true;
        }
        let maybe_native_context = Map::raw_native_context_or_null(meta_map.arrow());
        *native_context = maybe_native_context.base.ptr();
        // The value might be equal to Smi::uninitialized_deserialization_value()
        // during NativeContext deserialization.
        !is_smi_object(maybe_native_context) && !is_null_object(maybe_native_context)
    }
}

impl NativeContextStats {
    #[inline(always)]
    pub unsafe fn has_external_bytes(this: *mut Self, map: Tagged<Map>) -> bool {
        let instance_type = Map::instance_type(map.arrow());
        instance_type == instance_types::JS_ARRAY_BUFFER_TYPE || is_external_string(instance_type)
    }

    #[inline(always)]
    pub unsafe fn increment_size(
        this: *mut Self,
        context: usize,
        map: Tagged<Map>,
        object: TaggedHeapObject,
        size: usize,
    ) {
        let p = UnorderedMapUsizeUsize::index(&raw mut (*this).size_by_context, &raw const context);
        *p = (*p).wrapping_add(size);
        if Self::has_external_bytes(this, map) {
            Self::increment_external_size(this, context, map, object);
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
    pub isolate: *mut Isolate,
    pub factory: *mut Factory,
    pub result: Handle<JSObject>,
    pub other: VectorJSObjectHandleAllocator,
    pub detailed: bool,
}

impl MemoryMeasurementResultBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorJSObjectHandleAllocator::destroy(&raw mut (*this).other); }

    #[inline]
    pub unsafe fn new(isolate: *mut v8_isolate::Isolate) -> Self {
        let mut this = Self {
            isolate: isolate as *mut Isolate,
            factory: std::ptr::null_mut::<Factory>(),
            result: rt::room!(Handle<JSObject>),
            other: rt::room!(VectorJSObjectHandleAllocator),
            detailed: false,
        };
        this.factory = Isolate::factory(this.isolate);
        this.result = Handle::<JSObject>::new();
        this.other = VectorJSObjectHandleAllocator::new();
        this.detailed = false;
        this.result = Self::new_js_object(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn add_total(this: *mut Self, estimate: usize, lower_bound: usize, upper_bound: usize) {
        Self::add_property(
            this,
            DirectHandle::<JSObject>::from_handle((*this).result),
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::total_string::<Isolate>(
                (*this).factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_handle_js_object(Self::new_result(this, estimate, lower_bound, upper_bound)),
        );
    }

    #[inline]
    pub unsafe fn add_current(this: *mut Self, estimate: usize, lower_bound: usize, upper_bound: usize) {
        (*this).detailed = true;
        Self::add_property(
            this,
            DirectHandle::<JSObject>::from_handle((*this).result),
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::current_string::<Isolate>(
                (*this).factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_handle_js_object(Self::new_result(this, estimate, lower_bound, upper_bound)),
        );
    }

    #[inline]
    pub unsafe fn add_other(this: *mut Self, estimate: usize, lower_bound: usize, upper_bound: usize) {
        (*this).detailed = true;
        VectorJSObjectHandleAllocator::push_back_move_move(
            &raw mut (*this).other,
            Self::new_result(this, estimate, lower_bound, upper_bound),
        );
    }

    #[inline]
    pub unsafe fn add_wasm(this: *mut Self, code: usize, metadata: usize) {
        let wasm = DirectHandle::<JSObject>::from_handle(Self::new_js_object(this));
        Self::add_property(
            this,
            wasm,
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                (*this).factory as *mut FactoryBase<Factory>,
                c"code".as_ptr(),
                AllocationType::Young,
            )),
            Self::new_number(this, code),
        );
        Self::add_property(
            this,
            wasm,
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                (*this).factory as *mut FactoryBase<Factory>,
                c"metadata".as_ptr(),
                AllocationType::Young,
            )),
            Self::new_number(this, metadata),
        );
        Self::add_property(
            this,
            DirectHandle::<JSObject>::from_handle((*this).result),
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                (*this).factory as *mut FactoryBase<Factory>,
                c"WebAssembly".as_ptr(),
                AllocationType::Young,
            )),
            DirectHandle::<Object>::from_direct_handle_js_object(wasm),
        );
    }

    #[inline]
    pub unsafe fn build(this: *mut Self) -> DirectHandle<JSObject> {
        if (*this).detailed {
            let length = VectorJSObjectHandleAllocator::size(&raw const (*this).other) as u32;
            let other = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                (*this).factory as *mut FactoryBase<Factory>,
                length,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            for i in 0..length {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    other.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    TaggedObject::from_tagged_impl(
                        (*VectorJSObjectHandleAllocator::index(&raw mut (*this).other, i as usize)).deref().base.base,
                    ),
                    DEFAULT_MODE,
                );
            }
            Self::add_property(
                this,
                DirectHandle::<JSObject>::from_handle((*this).result),
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::other_string::<Isolate>((*this).factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::from_handle_js_array(Factory::new_js_array_with_elements(
                    (*this).factory,
                    DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(other),
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    AllocationType::Young,
                )),
            );
        }
        DirectHandle::from_handle((*this).result)
    }

    #[inline]
    pub unsafe fn new_result(
        this: *mut Self,
        estimate: usize,
        lower_bound: usize,
        upper_bound: usize,
    ) -> Handle<JSObject> {
        let result = Self::new_js_object(this);
        let estimate_obj = Self::new_number(this, estimate);
        Self::add_property(
            this,
            DirectHandle::<JSObject>::from_handle(result),
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::js_memory_estimate_string::<Isolate>(
                    (*this).factory as *mut FactoryBase<Factory>,
                ),
            ),
            estimate_obj,
        );
        let range =
            DirectHandle::<Object>::from_direct_handle_js_array(Self::new_range(this, lower_bound, upper_bound));
        Self::add_property(
            this,
            DirectHandle::<JSObject>::from_handle(result),
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::js_memory_range_string::<
                Isolate,
            >(
                (*this).factory as *mut FactoryBase<Factory>
            )),
            range,
        );
        result
    }

    #[inline]
    pub unsafe fn new_number(this: *mut Self, value: usize) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_direct_handle_number(FactoryBase::<Factory>::new_number_from_size(
            (*this).factory as *mut FactoryBase<Factory>,
            value,
        ))
    }

    #[inline]
    pub unsafe fn new_js_object(this: *mut Self) -> Handle<JSObject> {
        Factory::new_js_object(
            (*this).factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    #[inline]
    pub unsafe fn new_range(this: *mut Self, lower_bound: usize, upper_bound: usize) -> DirectHandle<JSArray> {
        let lower = Self::new_number(this, lower_bound);
        let upper = Self::new_number(this, upper_bound);
        let elements = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            (*this).factory as *mut FactoryBase<Factory>,
            2,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            lower.deref_object(),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            1,
            upper.deref_object(),
            DEFAULT_MODE,
        );
        DirectHandle::from_handle(Factory::new_js_array_with_elements(
            (*this).factory,
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(elements),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ))
    }

    #[inline]
    pub unsafe fn add_property(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        name: DirectHandle<String>,
        value: DirectHandle<Object>,
    ) {
        JSObject::add_property((*this).isolate, object, DirectHandle::<Name>::from_direct_handle(name), value, NONE);
    }
}

impl rt::Destroy for MemoryMeasurementResultBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryMeasurementResultBuilder) { MemoryMeasurementResultBuilder::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegate {
    pub base: v8_statistics::MeasureMemoryDelegate,
    pub isolate: *mut v8_isolate::Isolate,
    pub context: Global<Context>,
    pub promise: Global<PromiseResolver>,
    pub mode: MeasureMemoryMode,
}

impl MeasureMemoryDelegate {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MEASURE_MEMORY_DELEGATE_VTABLE.0.0.slots as *const rt::Table;
        Global::<PromiseResolver>::destroy(&raw mut (*this).promise);
        Global::<Context>::destroy(&raw mut (*this).context);
        v8_statistics::MeasureMemoryDelegate::destroy(this as *mut v8_statistics::MeasureMemoryDelegate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegateVtable {
    pub destroy: unsafe fn(*mut MeasureMemoryDelegate),
    pub delete: unsafe fn(*mut MeasureMemoryDelegate),
    pub should_measure: unsafe fn(*mut MeasureMemoryDelegate, usize) -> bool,
    pub measurement_complete: unsafe fn(*mut MeasureMemoryDelegate, MeasureMemoryDelegateResult),
}

pub static MEASURE_MEMORY_DELEGATE_VTABLE: rt::Const<(rt::VTable<MeasureMemoryDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MeasureMemoryDelegateVtable {
            destroy: MeasureMemoryDelegate::destroy,
            delete: |p0| unsafe {
                MeasureMemoryDelegate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            should_measure: |p0, p1| unsafe { MeasureMemoryDelegate::should_measure(p0, rt::same_bytes(p1)) },
            measurement_complete: MeasureMemoryDelegate::measurement_complete,
        },
    },));

impl MeasureMemoryDelegate {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        context: Local<Context>,
        promise: Local<PromiseResolver>,
        mode: MeasureMemoryMode,
    ) {
        *(this as *mut v8_statistics::MeasureMemoryDelegate) = v8_statistics::MeasureMemoryDelegate::new();
        (*this).base.vptr = &raw const MEASURE_MEMORY_DELEGATE_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).context = Global::<Context>::with_isolate((*this).isolate, context);
        (*this).promise = Global::<PromiseResolver>::with_isolate((*this).isolate, promise);
        (*this).mode = mode;
    }

    /// v8::MeasureMemoryDelegate overrides:
    pub unsafe fn should_measure(this: *mut Self, other_context: Local<Context>) -> bool {
        Local::<Value>::eq::<Value>(
            &Context::get_security_token(Local::<Context>::arrow(&PersistentBase::<Context>::get(
                &raw const (*this).context.base,
                (*this).isolate,
            ))),
            &Context::get_security_token(Local::<Context>::arrow(&raw const other_context)),
        )
    }

    pub unsafe fn measurement_complete(this: *mut Self, result: MeasureMemoryDelegateResult) {
        let shared_size = result.unattributed_size_in_bytes;
        let wasm_code = result.wasm_code_size_in_bytes;
        let wasm_metadata = result.wasm_metadata_size_in_bytes;
        let v8_context = PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate);
        rt::object!(scope = ContextScope::construct(v8_context));
        let mut total_size: usize = 0;
        let mut current_size: usize = 0;
        for i in 0..(*result.contexts).size() {
            total_size = total_size.wrapping_add(*(*result.sizes_in_bytes).index(i));
            if PersistentBase::<Context>::eq_local(&raw const (*this).context.base, (*result.contexts).index(i)) {
                current_size = *(*result.sizes_in_bytes).index(i);
            }
        }
        rt::scoped!(
            MemoryMeasurementResultBuilder,
            result_builder = MemoryMeasurementResultBuilder::new((*this).isolate)
        );
        MemoryMeasurementResultBuilder::add_total(
            &raw mut result_builder,
            total_size,
            total_size,
            total_size.wrapping_add(shared_size),
        );
        if wasm_code > 0 || wasm_metadata > 0 {
            MemoryMeasurementResultBuilder::add_wasm(&raw mut result_builder, wasm_code, wasm_metadata);
        }
        if matches!((*this).mode, MeasureMemoryMode::Detailed) {
            MemoryMeasurementResultBuilder::add_current(
                &raw mut result_builder,
                current_size,
                current_size,
                current_size.wrapping_add(shared_size),
            );
            let mut i: usize = 0;
            while i < (*result.contexts).size() {
                if PersistentBase::<Context>::ne_local(&raw const (*this).context.base, (*result.contexts).index(i)) {
                    let other_size = *(*result.sizes_in_bytes).index(i);
                    MemoryMeasurementResultBuilder::add_other(
                        &raw mut result_builder,
                        other_size,
                        other_size,
                        other_size.wrapping_add(shared_size),
                    );
                }
                i += 1;
            }
        }
        let v8_result = to_api_handle::<v8_object::Object>(DirectHandle::<Object>::from_direct_handle_js_object(
            MemoryMeasurementResultBuilder::build(&raw mut result_builder),
        ));
        let v8_promise = PersistentBase::<PromiseResolver>::get(&raw const (*this).promise.base, (*this).isolate);
        if PromiseResolver::resolve(
            Local::<PromiseResolver>::arrow(&raw const v8_promise),
            v8_context,
            Local::<Value>::from_local_object(v8_result),
        )
        .is_nothing()
        {
            check!(
                Isolate::is_execution_terminating((*this).isolate as *mut Isolate),
                c"reinterpret_cast<Isolate*>(isolate_)->is_execution_terminating()"
            );
        }
    }
}

impl MemoryMeasurement {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        ListMemoryMeasurementRequest::construct(&raw mut (*this).received);
        ListMemoryMeasurementRequest::construct(&raw mut (*this).processing);
        ListMemoryMeasurementRequest::construct(&raw mut (*this).done);
        (*this).isolate = isolate;
        (*this).task_runner = Heap::get_foreground_task_runner(Isolate::heap(isolate), TaskPriority::UserBlocking);
        (*this).reporting_task_pending = false;
        (*this).delayed_gc_task_pending = false;
        (*this).eager_gc_task_pending = false;
        RandomNumberGenerator::construct(&raw mut (*this).random_number_generator);
        if (*V8_FLAGS.p()).random_seed.to_i32() != 0 {
            RandomNumberGenerator::set_seed(
                &raw mut (*this).random_number_generator,
                (*V8_FLAGS.p()).random_seed.to_i32() as isize,
            );
        }
    }

    pub unsafe fn enqueue_request(
        this: *mut Self,
        mut delegate: UniquePtrMeasureMemoryDelegate,
        execution: MeasureMemoryExecution,
        contexts: *const VectorNativeContext,
    ) -> bool {
        let _delegate = rt::guard(&raw mut delegate);
        let length = VectorNativeContext::size(contexts) as u32;
        let weak_contexts = DirectHandle::<WeakFixedArray>::from_handle(FactoryBase::<Factory>::new_weak_fixed_array(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            length,
            AllocationType::Young,
        ));
        for i in 0..length {
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_value_u32(
                weak_contexts.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                i,
                TaggedMaybeObject::from_tagged_weak::<NativeContext>(make_weak::<NativeContext>(
                    (*VectorNativeContext::index_const(contexts, i as usize)).deref(),
                )),
                DEFAULT_MODE,
            );
        }
        let global_weak_contexts =
            GlobalHandles::create::<WeakFixedArray>(Isolate::global_handles((*this).isolate), weak_contexts.deref());
        // contexts
        // sizes
        // shared
        // wasm_code
        // wasm_metadata
        let mut request = rt::room!(MemoryMeasurementRequest); // timer
        request.delegate = UniquePtrMeasureMemoryDelegate::new_move(/* delegate */ &raw mut delegate);
        request.contexts = global_weak_contexts;
        VectorElementOfImplCorpusTypeAllocator::construct(&raw mut request.sizes, length as usize);
        request.shared = 0;
        request.wasm_code = 0;
        request.wasm_metadata = 0;
        request.timer = ElapsedTimer::new();
        let _request = rt::guard(&raw mut request);
        ElapsedTimer::start(&raw mut request.timer);
        ListMemoryMeasurementRequest::push_back_move(&raw mut (*this).received, &raw mut request);
        Self::schedule_gc_task(this, execution);
        true
    }

    pub unsafe fn start_processing(ret: *mut VectorElementOfImplCorpusTypeAllocator, this: *mut Self) {
        if ListMemoryMeasurementRequest::empty(&raw const (*this).received) {
            *ret = VectorElementOfImplCorpusTypeAllocator::new();
            return;
        }
        rt::scoped!(UnorderedSetUsize, unique_contexts = UnorderedSetUsize::new());
        ListMemoryMeasurementRequest::assign_move(&raw mut (*this).processing, &raw mut (*this).received);
        let mut begin = ListMemoryMeasurementRequest::begin(&raw mut (*this).processing);
        let end = ListMemoryMeasurementRequest::end(&raw mut (*this).processing);
        while ne::<MemoryMeasurementRequest>(begin, end) {
            let request = begin.deref() as *const MemoryMeasurementRequest;
            let contexts = DirectHandle::<WeakFixedArray>::from_handle((*request).contexts);
            let contexts_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                contexts.arrow().arrow().arrow() as *const FixedArrayBase,
            ));
            for i in 0..contexts_len {
                let mut context = TaggedHeapObject::new();
                if <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                    contexts.arrow().arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                    i,
                )
                .base
                .get_heap_object_with_result(&raw mut context)
                {
                    UnorderedSetUsize::insert(&raw mut unique_contexts, &mut context.base.ptr());
                }
            }
            __list_iterator::<MemoryMeasurementRequest>::inc(&raw mut begin);
        }
        VectorElementOfImplCorpusTypeAllocator::construct_with_first_first_2::<
            HashConstIteratorUsizeHashNodePtr,
            *mut __hash_node<usize, usize>,
        >(
            ret, UnorderedSetUsize::begin(&raw mut unique_contexts), UnorderedSetUsize::end(&raw mut unique_contexts)
        );
    }

    pub unsafe fn finish_processing(this: *mut Self, stats: *const NativeContextStats) {
        if ListMemoryMeasurementRequest::empty(&raw const (*this).processing) {
            return;
        }
        let shared = NativeContextStats::get(stats, MarkingWorklists::SHARED_CONTEXT);
        let wasm_code = WasmCodeManager::committed_code_space(get_wasm_code_manager());
        let wasm_metadata = WasmEngine::estimate_current_memory_consumption(get_wasm_engine()).wrapping_add(<WasmWrapperCache<ImportWrapperCacheKey>>::estimate_current_memory_consumption(get_wasm_import_wrapper_cache() as *const WasmWrapperCache<ImportWrapperCacheKey>)).wrapping_add(WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::estimate_current_memory_consumption(get_wasm_stack_entry_wrapper_cache() as *const WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>));
        while !ListMemoryMeasurementRequest::empty(&raw const (*this).processing) {
            rt::scoped!(
                MemoryMeasurementRequest,
                request = MemoryMeasurementRequest::new_move(ListMemoryMeasurementRequest::front(
                    &raw mut (*this).processing
                ))
            );
            ListMemoryMeasurementRequest::pop_front(&raw mut (*this).processing);
            let length = VectorElementOfImplCorpusTypeAllocator::size(&raw const request.sizes) as u32;
            for i in 0..length {
                let mut context = TaggedHeapObject::new();
                if !<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                    request.contexts.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                    i,
                )
                .base
                .get_heap_object_with_result(&raw mut context)
                {
                    continue;
                }
                *VectorElementOfImplCorpusTypeAllocator::index(&raw mut request.sizes, i as usize) =
                    NativeContextStats::get(stats, context.base.ptr());
            }
            request.shared = shared;
            request.wasm_code = wasm_code;
            request.wasm_metadata = wasm_metadata;
            ListMemoryMeasurementRequest::push_back_move(&raw mut (*this).done, &raw mut request);
        }
        Self::schedule_reporting_task(this);
    }

    pub unsafe fn schedule_reporting_task(this: *mut Self) {
        if (*this).reporting_task_pending {
            return;
        }
        (*this).reporting_task_pending = true;
        {
            rt::temp!(t, function_6);
            rt::temp!(t_2, UniquePtrCancelableTask);
            TaskRunner::post_task(
                (*this).task_runner.arrow(),
                UniquePtrTask::from_unique_ptr_cancelable_task({
                    *t_2.p() = make_cancelable_task((*this).isolate, {
                        function_6::construct::<ScheduleReportingTaskClosure>(
                            t.p(),
                            ScheduleReportingTaskClosure { this_: this },
                        );
                        t.live()
                    });
                    t_2.live()
                }),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_135_VALUE.p() }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleReportingTaskClosure {
    pub this_: *mut MemoryMeasurement,
}

impl ScheduleReportingTaskClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        (*(*this).this_).reporting_task_pending = false;
        MemoryMeasurement::report_results((*this).this_);
    }
}

impl Call for ScheduleReportingTaskClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ScheduleReportingTaskClosure::call(this) }
}

impl MemoryMeasurement {
    pub unsafe fn is_gc_task_pending(this: *mut Self, execution: MeasureMemoryExecution) -> bool {
        if matches!(execution, MeasureMemoryExecution::Eager) {
            (*this).eager_gc_task_pending
        } else {
            (*this).delayed_gc_task_pending
        }
    }

    pub unsafe fn set_gc_task_pending(this: *mut Self, execution: MeasureMemoryExecution) {
        if matches!(execution, MeasureMemoryExecution::Eager) {
            (*this).eager_gc_task_pending = true;
        } else {
            (*this).delayed_gc_task_pending = true;
        }
    }

    pub unsafe fn set_gc_task_done(this: *mut Self, execution: MeasureMemoryExecution) {
        if matches!(execution, MeasureMemoryExecution::Eager) {
            (*this).eager_gc_task_pending = false;
        } else {
            (*this).delayed_gc_task_pending = false;
        }
    }

    pub unsafe fn schedule_gc_task(this: *mut Self, execution: MeasureMemoryExecution) {
        if matches!(execution, MeasureMemoryExecution::Lazy) {
            return;
        }
        if Self::is_gc_task_pending(this, execution) {
            return;
        }
        Self::set_gc_task_pending(this, execution);
        rt::scoped!(
            UniquePtrCancelableTask,
            task = {
                rt::temp!(t, function_6);
                make_cancelable_task((*this).isolate, {
                    function_6::construct::<ScheduleGCTaskClosure>(
                        t.p(),
                        ScheduleGCTaskClosure { this_: this, execution },
                    );
                    t.live()
                })
            }
        );
        if matches!(execution, MeasureMemoryExecution::Eager) {
            TaskRunner::post_task(
                (*this).task_runner.arrow(),
                UniquePtrTask::from_unique_ptr_cancelable_task(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_238_VALUE.p() }),
            );
        } else {
            TaskRunner::post_delayed_task(
                (*this).task_runner.arrow(),
                UniquePtrTask::from_unique_ptr_cancelable_task(&raw mut task),
                Self::next_gc_task_delay_in_seconds(this) as f64,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_103_VALUE.p() }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleGCTaskClosure {
    pub this_: *mut MemoryMeasurement,
    pub execution: MeasureMemoryExecution,
}

impl ScheduleGCTaskClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        MemoryMeasurement::set_gc_task_done((*this).this_, (*this).execution);
        if ListMemoryMeasurementRequest::empty(&raw const (*(*this).this_).received) {
            return;
        }
        let heap = Isolate::heap((*(*this).this_).isolate);
        if (*V8_FLAGS.p()).incremental_marking.to_bool() {
            if IncrementalMarking::is_stopped(Heap::incremental_marking(heap)) {
                Heap::start_incremental_marking(
                    heap,
                    <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::MeasureMemory,
                    NO_GC_CALLBACK_FLAGS,
                    GarbageCollector::MARK_COMPACTOR,
                    c"missing reason".as_ptr(),
                );
            } else {
                if matches!((*this).execution, MeasureMemoryExecution::Eager) {
                    Heap::finalize_incremental_marking_atomically(heap, GarbageCollectionReason::MeasureMemory);
                }
                MemoryMeasurement::schedule_gc_task((*this).this_, (*this).execution);
            }
        } else {
            Heap::collect_garbage(
                heap,
                AllocationSpace::OLD_SPACE,
                GarbageCollectionReason::MeasureMemory,
                NO_GC_CALLBACK_FLAGS,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
            );
        }
    }
}

impl Call for ScheduleGCTaskClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ScheduleGCTaskClosure::call(this) }
}

impl MemoryMeasurement {
    pub unsafe fn next_gc_task_delay_in_seconds(this: *mut Self) -> i32 {
        Self::GC_TASK_DELAY_IN_SECONDS.wrapping_add(RandomNumberGenerator::next_int_with_max(
            &raw mut (*this).random_number_generator,
            Self::GC_TASK_DELAY_IN_SECONDS,
        ))
    }

    pub unsafe fn report_results(this: *mut Self) {
        while !ListMemoryMeasurementRequest::empty(&raw const (*this).done)
            && !Isolate::is_execution_terminating((*this).isolate)
        {
            rt::scoped!(
                MemoryMeasurementRequest,
                request =
                    MemoryMeasurementRequest::new_move(ListMemoryMeasurementRequest::front(&raw mut (*this).done))
            );
            ListMemoryMeasurementRequest::pop_front(&raw mut (*this).done);
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
            rt::scoped!(
                LocalVector<Context>,
                contexts = LocalVector::<Context>::new((*this).isolate as *mut v8_isolate::Isolate)
            );
            rt::scoped!(
                VectorElementOfImplCorpusTypeAllocator,
                size_in_bytes = VectorElementOfImplCorpusTypeAllocator::new()
            );
            let contexts_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                request.contexts.arrow().arrow() as *const FixedArrayBase,
            ));
            for i in 0..contexts_len {
                let mut raw_context = TaggedHeapObject::new();
                if !<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                    request.contexts.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                    i,
                )
                .base
                .get_heap_object_with_result(&raw mut raw_context)
                {
                    continue;
                }
                let context = Utils::convert::<HeapObject, Context>(
                    direct_handle_tagged::<TaggedHeapObject, HeapObject>(raw_context, (*this).isolate),
                );
                LocalVector::<Context>::push_back(&raw mut contexts, context);
                VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(
                    &raw mut size_in_bytes,
                    *VectorElementOfImplCorpusTypeAllocator::index(&raw mut request.sizes, i as usize),
                );
            }
            let object = request.delegate.arrow();
            ((**(object as *const *const v8_statistics::MeasureMemoryDelegateVtable)).measurement_complete)(
                object,
                MeasureMemoryDelegateResult {
                    contexts: &SpanContext::from_r_context(&raw mut contexts),
                    sizes_in_bytes: &span::<usize, *const usize>::from_r_vector_ref(&raw mut size_in_bytes),
                    unattributed_size_in_bytes: request.shared,
                    wasm_code_size_in_bytes: request.wasm_code,
                    wasm_metadata_size_in_bytes: request.wasm_metadata,
                },
            );
            Histogram::add_sample(
                Counters::measure_memory_delay_ms(Isolate::counters((*this).isolate)) as *mut Histogram,
                TimeDelta::in_milliseconds(&ElapsedTimer::elapsed(&raw const request.timer)) as i32,
            );
        }
    }

    pub unsafe fn default_delegate(
        isolate: *mut v8_isolate::Isolate,
        context: Local<Context>,
        promise: Local<PromiseResolver>,
        mode: MeasureMemoryMode,
    ) -> UniquePtrMeasureMemoryDelegate {
        UniquePtrMeasureMemoryDelegate::from_unique_ptr::<UniquePtrMeasureMemoryDelegate_2, MeasureMemoryDelegate>(
            &mut rt::scoped(make_unique_measure_memory_delegate(isolate, context, promise, mode)).0,
        )
    }
}

impl NativeContextStats {
    pub unsafe fn clear(this: *mut Self) { UnorderedMapUsizeUsize::clear_2(&raw mut (*this).size_by_context); }

    pub unsafe fn merge(this: *mut Self, other: *const Self) {
        let mut begin = UnorderedMapUsizeUsize::begin_const(&raw const (*other).size_by_context);
        let end = UnorderedMapUsizeUsize::end_const(&raw const (*other).size_by_context);
        while !eq_hash_const_iterator::<usize, usize>(begin, end) {
            let it = begin.deref();
            let v = (*it).second;
            let p = UnorderedMapUsizeUsize::index(&raw mut (*this).size_by_context, &raw const (*it).first);
            *p = (*p).wrapping_add(v);
            __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeUsizeUsize>>::inc(&raw mut begin);
        }
    }

    pub unsafe fn increment_external_size(this: *mut Self, context: usize, map: Tagged<Map>, object: TaggedHeapObject) {
        let instance_type = Map::instance_type(map.arrow());
        let mut external_size: usize = 0;
        if instance_type == instance_types::JS_ARRAY_BUFFER_TYPE {
            let js_array_buffer = cast::<TaggedHeapObject, Tagged<JSArrayBuffer>, JSArrayBuffer, HeapObject>(object);
            if !*StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(js_array_buffer.arrow())) {
                // Reading the JS-visible byte length of a non-shared ArrayBuffer during
                // concurrent marking can cause a data race because the main thread may
                // update it concurrently (e.g. when materializing an on-heap TypedArray's
                // buffer, detaching, or resizing a RAB). Instead, we use the atomically
                // updated accounting length from the extension.
                let ext = JSArrayBuffer::extension(js_array_buffer.arrow());
                if !ext.is_null() {
                    external_size = ArrayBufferExtension::accounting_length(ext);
                }
            } else {
                // For SharedArrayBuffers, accounting_length() is always 0 (see
                // BackingStore::per_isolate_accounting_length()), so use get_byte_length().
                external_size = JSArrayBuffer::get_byte_length(js_array_buffer.arrow());
            }
        } else {
            external_size = ExternalString::external_payload_size(
                cast::<TaggedHeapObject, Tagged<ExternalString>, ExternalString, HeapObject>(object).arrow(),
            ) as usize;
        }
        let p = UnorderedMapUsizeUsize::index(&raw mut (*this).size_by_context, &raw const context);
        *p = (*p).wrapping_add(external_size);
    }
}
