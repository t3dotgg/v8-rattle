// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-measurement-inl.h, src/heap/memory-measurement.cc, src/heap/memory-measurement.h

use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_local_handle::{LocalVector_Context, Local_Context, Local_Resolver, Local_Value};
use crate::include::v8_persistent_handle::{
    Global_Context, Global_Resolver, PersistentBase_Context, PersistentBase_Resolver,
};
use crate::include::v8_platform::{TaskRunner, task_priority};
use crate::include::v8_promise::Promise_Resolver;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{
    MeasureMemoryDelegate_Result_, MeasureMemoryExecution, MeasureMemoryMode, measure_memory_execution,
    measure_memory_mode,
};
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::shared_ptr::shared_ptr_TaskRunner;
use crate::lib::__utility::pair::pair_const_usize_usize;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_4acbc, __Cr_source_location___impl_value_8f075,
    __Cr_source_location___impl_value_a7434, source_location,
};
use crate::lib::unordered_map::{__hash_map_const_iterator_1177, unordered_map_usize_usize};
use crate::lib::unordered_set::unordered_set_usize;
use crate::src::api::api::{ToApiHandle_Object, Utils};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{
    PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck, SafeHeapObjectSize, SharedFlag,
};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{
    AllocationHint, OLD_SPACE, PtrComprCageBase, allocation_type, garbage_collection_reason, garbage_collector,
    new_js_object_type,
};
use crate::src::copies::base::flags::GCFlags;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_MeasureMemoryDelegate_1f441, __Cr_unique_ptr_Task_abff1, make_unique_ca31,
    unique_ptr_CancelableTask,
};
use crate::src::copies::lib::__vector::vector::{vector_Handle_JSObject, vector_Handle_NativeContext};
use crate::src::copies::lib::list::{
    __list_iterator_Request_void_ptr, list_Request, op_ne___list_iterator_Request_void_ptr_ref,
};
use crate::src::copies::lib::span::{span_const_Local_Context, span_const_usize};
use crate::src::copies::lib::unordered_map::op_eq___hash_map_const_iterator_1177_ref;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_FixedArrayBase, DirectHandle_JSArray, DirectHandle_JSFunction,
    DirectHandle_JSObject, DirectHandle_Name, DirectHandle_Object, DirectHandle_String_, DirectHandle_WeakFixedArray,
    HandleScope, Handle_JSObject, Handle_WeakFixedArray, direct_handle_HeapObject,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::marking_worklist::MarkingWorklists;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{
    Cast_ExternalString_HeapObject_Tagged, Cast_JSArrayBuffer_HeapObject_Tagged, Cast_WasmCustomMap_Map_Tagged,
};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakFixedArray_MaybeObject};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{IsExternalString_InstanceType, JS_ARRAY_BUFFER_TYPE};
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::{IsMetaMap, Map};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::oddball_predicates::IsNull;
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::ExternalString;
use crate::src::objects::tagged::{
    MakeWeak_NativeContext, Tagged_HeapObject, Tagged_Map, Tagged_MaybeObject, Tagged_Object,
};
use crate::src::tasks::task_utils::MakeCancelableTask;
use crate::src::wasm::wasm_code_manager::WasmCodeManager;
use crate::src::wasm::wasm_engine::{
    GetWasmCodeManager, GetWasmEngine, GetWasmImportWrapperCache, GetWasmStackEntryWrapperCache, WasmEngine,
};
use crate::src::wasm::wasm_objects::WasmCustomMap;
use crate::src::wasm::wasm_wrapper_cache::{
    WasmWrapperCache_ImportWrapperCacheKey, WasmWrapperCache_StackEntryWrapperCacheKey,
};

impl NativeContextInferrer {
    #[inline(always)]
    pub unsafe fn Infer(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        map: Tagged_Map,
        object: Tagged_HeapObject,
        native_context: *mut usize,
    ) -> bool {
        let meta_map = HeapObject::map(map.op_arrow() as *const HeapObject);
        if !IsMetaMap(meta_map) {
            *native_context = WasmCustomMap::native_context_for_wrapper(
                Cast_WasmCustomMap_Map_Tagged(map, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
            .base
            .base
            .ptr();
            return true;
        }
        let maybe_native_context = Map::raw_native_context_or_null(meta_map.op_arrow());
        *native_context = maybe_native_context.base.ptr();
        // The value might be equal to Smi::uninitialized_deserialization_value()
        // during NativeContext deserialization.
        !IsSmi_Tagged_Object(maybe_native_context) && !IsNull(maybe_native_context)
    }
}

impl NativeContextStats {
    #[inline(always)]
    pub unsafe fn HasExternalBytes(this: *mut Self, map: Tagged_Map) -> bool {
        let instance_type = Map::instance_type(map.op_arrow());
        instance_type == JS_ARRAY_BUFFER_TYPE || IsExternalString_InstanceType(instance_type)
    }

    #[inline(always)]
    pub unsafe fn IncrementSize(
        this: *mut Self,
        context: usize,
        map: Tagged_Map,
        object: Tagged_HeapObject,
        size: usize,
    ) {
        let p_1 = unordered_map_usize_usize::op_index(&raw mut (*this).size_by_context_, &raw const context);
        *p_1 = (*p_1).wrapping_add(size);
        if Self::HasExternalBytes(this, map) {
            Self::IncrementExternalSize(this, context, map, object);
        }
    }
}

// Must only be used from stack.
//
// TODO(374253377): This should be implemented purely on the public API and move
// to d8. There's no reason V8 would need to provide a default delegate on its
// API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementResultBuilder {
    pub isolate_: *mut Isolate,
    pub factory_: *mut Factory,
    pub result_: Handle_JSObject,
    pub other_: vector_Handle_JSObject,
    pub detailed_: bool,
}

impl rt::Destroy for MemoryMeasurementResultBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryMeasurementResultBuilder) { MemoryMeasurementResultBuilder::dtor(this) }
}

impl MemoryMeasurementResultBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Handle_JSObject::dtor(&raw mut (*this).other_); }

    #[inline]
    pub unsafe fn new(isolate: *mut crate::include::v8_isolate::Isolate) -> Self {
        let mut this = Self {
            isolate_: isolate as *mut Isolate,
            factory_: std::ptr::null_mut::<Factory>(),
            result_: rt::room!(Handle_JSObject),
            other_: rt::room!(vector_Handle_JSObject),
            detailed_: false,
        };
        this.factory_ = Isolate::factory(this.isolate_);
        this.result_ = Handle_JSObject::new();
        this.other_ = vector_Handle_JSObject::new();
        this.detailed_ = false;
        this.result_ = Self::NewJSObject(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn AddTotal(this: *mut Self, estimate: usize, lower_bound: usize, upper_bound: usize) {
        Self::AddProperty(
            this,
            DirectHandle_JSObject::new_JSObject((*this).result_),
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::total_string(
                (*this).factory_ as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_JSObject(Self::NewResult(this, estimate, lower_bound, upper_bound)),
        );
    }

    #[inline]
    pub unsafe fn AddCurrent(this: *mut Self, estimate: usize, lower_bound: usize, upper_bound: usize) {
        (*this).detailed_ = true;
        Self::AddProperty(
            this,
            DirectHandle_JSObject::new_JSObject((*this).result_),
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::current_string(
                (*this).factory_ as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_JSObject(Self::NewResult(this, estimate, lower_bound, upper_bound)),
        );
    }

    #[inline]
    pub unsafe fn AddOther(this: *mut Self, estimate: usize, lower_bound: usize, upper_bound: usize) {
        (*this).detailed_ = true;
        vector_Handle_JSObject::__Cr_push_back_Handle_JSObject_ref_b1333(
            &raw mut (*this).other_,
            &mut Self::NewResult(this, estimate, lower_bound, upper_bound),
        );
    }

    #[inline]
    pub unsafe fn AddWasm(this: *mut Self, code: usize, metadata: usize) {
        let wasm = DirectHandle_JSObject::new_JSObject(Self::NewJSObject(this));
        Self::AddProperty(
            this,
            wasm,
            DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                (*this).factory_ as *mut FactoryBase_Factory,
                c"code".as_ptr(),
                allocation_type::kYoung,
            )),
            Self::NewNumber(this, code),
        );
        Self::AddProperty(
            this,
            wasm,
            DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                (*this).factory_ as *mut FactoryBase_Factory,
                c"metadata".as_ptr(),
                allocation_type::kYoung,
            )),
            Self::NewNumber(this, metadata),
        );
        Self::AddProperty(
            this,
            DirectHandle_JSObject::new_JSObject((*this).result_),
            DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                (*this).factory_ as *mut FactoryBase_Factory,
                c"WebAssembly".as_ptr(),
                allocation_type::kYoung,
            )),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(wasm),
        );
    }

    #[inline]
    pub unsafe fn Build(this: *mut Self) -> DirectHandle_JSObject {
        if (*this).detailed_ {
            let length = vector_Handle_JSObject::size(&raw const (*this).other_) as u32;
            let other = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                (*this).factory_ as *mut FactoryBase_Factory,
                length,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            for i in 0..length {
                TaggedArrayBase_FixedArray_Object::set(
                    other.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        (*vector_Handle_JSObject::op_index(&raw mut (*this).other_, i as usize)).op_deref().base.base,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            }
            Self::AddProperty(
                this,
                DirectHandle_JSObject::new_JSObject((*this).result_),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::other_string(
                    (*this).factory_ as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_JSArray(Factory::NewJSArrayWithElements(
                    (*this).factory_,
                    DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(other),
                    TERMINAL_FAST_ELEMENTS_KIND,
                    allocation_type::kYoung,
                )),
            );
        }
        DirectHandle_JSObject::new_JSObject((*this).result_)
    }

    #[inline]
    pub unsafe fn NewResult(
        this: *mut Self,
        estimate: usize,
        lower_bound: usize,
        upper_bound: usize,
    ) -> Handle_JSObject {
        let result = Self::NewJSObject(this);
        let estimate_obj = Self::NewNumber(this, estimate);
        Self::AddProperty(
            this,
            DirectHandle_JSObject::new_JSObject(result),
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::jsMemoryEstimate_string(
                (*this).factory_ as *mut FactoryBase_Factory,
            )),
            estimate_obj,
        );
        let range =
            DirectHandle_Object::new_JSArray_DirectHandle_JSArray(Self::NewRange(this, lower_bound, upper_bound));
        Self::AddProperty(
            this,
            DirectHandle_JSObject::new_JSObject(result),
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::jsMemoryRange_string(
                (*this).factory_ as *mut FactoryBase_Factory,
            )),
            range,
        );
        result
    }

    #[inline]
    pub unsafe fn NewNumber(this: *mut Self, value: usize) -> DirectHandle_Object {
        DirectHandle_Object::new_Number_DirectHandle_Number(FactoryBase_Factory::NewNumberFromSize_0(
            (*this).factory_ as *mut FactoryBase_Factory,
            value,
        ))
    }

    #[inline]
    pub unsafe fn NewJSObject(this: *mut Self) -> Handle_JSObject {
        Factory::NewJSObject(
            (*this).factory_,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function((*this).isolate_)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    #[inline]
    pub unsafe fn NewRange(this: *mut Self, lower_bound: usize, upper_bound: usize) -> DirectHandle_JSArray {
        let lower = Self::NewNumber(this, lower_bound);
        let upper = Self::NewNumber(this, upper_bound);
        let elements = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            (*this).factory_ as *mut FactoryBase_Factory,
            2,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        TaggedArrayBase_FixedArray_Object::set(
            elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            0,
            lower.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            1,
            upper.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
            (*this).factory_,
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(elements),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ))
    }

    #[inline]
    pub unsafe fn AddProperty(
        this: *mut Self,
        object: DirectHandle_JSObject,
        name: DirectHandle_String_,
        value: DirectHandle_Object,
    ) {
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            object,
            DirectHandle_Name::new_String__DirectHandle_String_(name),
            value,
            NONE,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegate {
    pub base: crate::include::v8_statistics::MeasureMemoryDelegate,
    pub isolate_: *mut crate::include::v8_isolate::Isolate,
    pub context_: Global_Context,
    pub promise_: Global_Resolver,
    pub mode_: MeasureMemoryMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegate_vtable {
    pub destroy: unsafe fn(*mut MeasureMemoryDelegate),
    pub delete: unsafe fn(*mut MeasureMemoryDelegate),
    pub ShouldMeasure: unsafe fn(*mut MeasureMemoryDelegate, usize) -> bool,
    pub MeasurementComplete: unsafe fn(*mut MeasureMemoryDelegate, MeasureMemoryDelegate_Result_),
}

pub static MeasureMemoryDelegate_VTABLE: rt::Const<(rt::VTable<MeasureMemoryDelegate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MeasureMemoryDelegate_vtable {
            destroy: MeasureMemoryDelegate::dtor,
            delete: |p0| unsafe {
                MeasureMemoryDelegate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ShouldMeasure: |p0, p1| unsafe { MeasureMemoryDelegate::ShouldMeasure(p0, rt::same_bytes(p1)) },
            MeasurementComplete: MeasureMemoryDelegate::MeasurementComplete,
        },
    },));

impl MeasureMemoryDelegate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MeasureMemoryDelegate_VTABLE.0.0.slots as *const rt::Table;
        Global_Resolver::dtor(&raw mut (*this).promise_);
        Global_Context::dtor(&raw mut (*this).context_);
        crate::include::v8_statistics::MeasureMemoryDelegate::dtor(
            this as *mut crate::include::v8_statistics::MeasureMemoryDelegate,
        );
    }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        context: Local_Context,
        promise: Local_Resolver,
        mode: MeasureMemoryMode,
    ) {
        *(this as *mut crate::include::v8_statistics::MeasureMemoryDelegate) =
            crate::include::v8_statistics::MeasureMemoryDelegate::new();
        (*this).base.vptr = &raw const MeasureMemoryDelegate_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).context_ = Global_Context::new_Context((*this).isolate_, context);
        (*this).promise_ = Global_Resolver::new_Resolver((*this).isolate_, promise);
        (*this).mode_ = mode;
    }

    pub unsafe fn ShouldMeasure(this: *mut Self, other_context: Local_Context) -> bool {
        Local_Value::op_eq_Value(
            &Context::GetSecurityToken(Local_Context::op_arrow(&PersistentBase_Context::Get(
                &raw const (*this).context_.base,
                (*this).isolate_,
            ))),
            &Context::GetSecurityToken(Local_Context::op_arrow(&raw const other_context)),
        )
    }

    pub unsafe fn MeasurementComplete(this: *mut Self, result: MeasureMemoryDelegate_Result_) {
        let shared_size = result.unattributed_size_in_bytes;
        let wasm_code = result.wasm_code_size_in_bytes;
        let wasm_metadata = result.wasm_metadata_size_in_bytes;
        let v8_context = PersistentBase_Context::Get(&raw const (*this).context_.base, (*this).isolate_);
        let mut scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut scope, v8_context);
        let _scope = rt::guard(&raw mut scope);
        let mut total_size: usize = 0;
        let mut current_size: usize = 0;
        for i in 0..(*result.contexts).size() {
            total_size = total_size.wrapping_add(*(*result.sizes_in_bytes).op_index(i));
            if PersistentBase_Context::op_eq_Context(&raw const (*this).context_.base, (*result.contexts).op_index(i)) {
                current_size = *(*result.sizes_in_bytes).op_index(i);
            }
        }
        let mut result_builder = MemoryMeasurementResultBuilder::new((*this).isolate_);
        let _result_builder = rt::guard(&raw mut result_builder);
        MemoryMeasurementResultBuilder::AddTotal(
            &raw mut result_builder,
            total_size,
            total_size,
            total_size.wrapping_add(shared_size),
        );
        if wasm_code > 0 || wasm_metadata > 0 {
            MemoryMeasurementResultBuilder::AddWasm(&raw mut result_builder, wasm_code, wasm_metadata);
        }
        if (*this).mode_ == measure_memory_mode::kDetailed {
            MemoryMeasurementResultBuilder::AddCurrent(
                &raw mut result_builder,
                current_size,
                current_size,
                current_size.wrapping_add(shared_size),
            );
            let mut i: usize = 0;
            while i < (*result.contexts).size() {
                if PersistentBase_Context::op_ne_Context(
                    &raw const (*this).context_.base,
                    (*result.contexts).op_index(i),
                ) {
                    let other_size = *(*result.sizes_in_bytes).op_index(i);
                    MemoryMeasurementResultBuilder::AddOther(
                        &raw mut result_builder,
                        other_size,
                        other_size,
                        other_size.wrapping_add(shared_size),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        let v8_result = ToApiHandle_Object(DirectHandle_Object::new_JSObject_DirectHandle_JSObject(
            MemoryMeasurementResultBuilder::Build(&raw mut result_builder),
        ));
        let v8_promise = PersistentBase_Resolver::Get(&raw const (*this).promise_.base, (*this).isolate_);
        if Promise_Resolver::Resolve(
            Local_Resolver::op_arrow(&raw const v8_promise),
            v8_context,
            Local_Value::new_Object(v8_result),
        )
        .IsNothing()
        {
            rt::check!(
                Isolate::is_execution_terminating((*this).isolate_ as *mut Isolate),
                V8_Fatal,
                c"reinterpret_cast<Isolate*>(isolate_)->is_execution_terminating()"
            );
        }
    }
}

impl MemoryMeasurement {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        list_Request::ctor(&raw mut (*this).received_);
        list_Request::ctor(&raw mut (*this).processing_);
        list_Request::ctor(&raw mut (*this).done_);
        (*this).isolate_ = isolate;
        (*this).task_runner_ = Heap::GetForegroundTaskRunner(Isolate::heap(isolate), task_priority::kUserBlocking);
        (*this).reporting_task_pending_ = false;
        (*this).delayed_gc_task_pending_ = false;
        (*this).eager_gc_task_pending_ = false;
        RandomNumberGenerator::ctor(&raw mut (*this).random_number_generator_);
        if (*v8_flags.p()).random_seed.to_i32() != 0 {
            RandomNumberGenerator::SetSeed(
                &raw mut (*this).random_number_generator_,
                (*v8_flags.p()).random_seed.to_i32() as isize,
            );
        }
    }

    pub unsafe fn EnqueueRequest(
        this: *mut Self,
        mut delegate: __Cr_unique_ptr_MeasureMemoryDelegate_1f441,
        execution: MeasureMemoryExecution,
        contexts: *const vector_Handle_NativeContext,
    ) -> bool {
        let _delegate = rt::guard(&raw mut delegate);
        let length = vector_Handle_NativeContext::size(contexts) as u32;
        let weak_contexts = DirectHandle_WeakFixedArray::new_WeakFixedArray(FactoryBase_Factory::NewWeakFixedArray(
            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            length,
            allocation_type::kYoung,
        ));
        for i in 0..length {
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                weak_contexts.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                i,
                Tagged_MaybeObject::new_Weak_NativeContext(MakeWeak_NativeContext(
                    (*vector_Handle_NativeContext::op_index(contexts, i as usize)).op_deref(),
                )),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
        }
        let global_weak_contexts =
            GlobalHandles::Create_WeakFixedArray(Isolate::global_handles((*this).isolate_), weak_contexts.op_deref());
        let mut request = rt::room!(MemoryMeasurement_Request);
        request.delegate = __Cr_unique_ptr_MeasureMemoryDelegate_1f441::new(&raw mut delegate);
        request.contexts = global_weak_contexts;
        vector_usize::ctor(&raw mut request.sizes, length as usize);
        request.shared = 0;
        request.wasm_code = 0;
        request.wasm_metadata = 0;
        request.timer = ElapsedTimer::new();
        let _request = rt::guard(&raw mut request);
        ElapsedTimer::Start(&raw mut request.timer);
        list_Request::push_back(&raw mut (*this).received_, &raw mut request);
        Self::ScheduleGCTask(this, execution);
        true
    }

    pub unsafe fn StartProcessing(ret: *mut vector_usize, this: *mut Self) {
        if list_Request::empty(&raw const (*this).received_) {
            *ret = vector_usize::__Cr_new_ed013();
            return;
        }
        let mut unique_contexts = unordered_set_usize::new();
        let _unique_contexts = rt::guard(&raw mut unique_contexts);
        list_Request::op_assign(&raw mut (*this).processing_, &raw mut (*this).received_);
        let mut begin_1 = list_Request::begin(&raw mut (*this).processing_);
        let end_1 = list_Request::end(&raw mut (*this).processing_);
        while op_ne___list_iterator_Request_void_ptr_ref(begin_1, end_1) {
            let request: *const MemoryMeasurement_Request = begin_1.op_deref();
            let contexts = DirectHandle_WeakFixedArray::new_WeakFixedArray((*request).contexts);
            let contexts_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*contexts.op_arrow().op_arrow().op_arrow()).base.base,
            ));
            for i in 0..contexts_len {
                let mut context = Tagged_HeapObject::new();
                if TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    contexts.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    i,
                )
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut context)
                {
                    unordered_set_usize::__Cr_insert_usize_ref_b7b15(&raw mut unique_contexts, &mut context.base.ptr());
                }
            }
            __list_iterator_Request_void_ptr::op_inc(&raw mut begin_1);
        }
        vector_usize::ctor_3cc6(
            ret,
            unordered_set_usize::begin(&raw mut unique_contexts),
            unordered_set_usize::end(&raw mut unique_contexts),
        );
    }

    pub unsafe fn FinishProcessing(this: *mut Self, stats: *const NativeContextStats) {
        if list_Request::empty(&raw const (*this).processing_) {
            return;
        }
        let shared = NativeContextStats::Get(stats, MarkingWorklists::kSharedContext);
        let wasm_code = WasmCodeManager::committed_code_space(GetWasmCodeManager());
        let wasm_metadata: usize = WasmEngine::EstimateCurrentMemoryConsumption(GetWasmEngine())
            .wrapping_add(WasmWrapperCache_ImportWrapperCacheKey::EstimateCurrentMemoryConsumption(
                GetWasmImportWrapperCache() as *const WasmWrapperCache_ImportWrapperCacheKey,
            ))
            .wrapping_add(WasmWrapperCache_StackEntryWrapperCacheKey::EstimateCurrentMemoryConsumption(
                GetWasmStackEntryWrapperCache() as *const WasmWrapperCache_StackEntryWrapperCacheKey,
            ));
        while !list_Request::empty(&raw const (*this).processing_) {
            let mut request = MemoryMeasurement_Request::new(list_Request::front(&raw mut (*this).processing_));
            let _request = rt::guard(&raw mut request);
            list_Request::pop_front(&raw mut (*this).processing_);
            let length = vector_usize::__Cr_size_const_9a6d6(&raw const request.sizes) as u32;
            for i in 0..length {
                let mut context = Tagged_HeapObject::new();
                if !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    request.contexts.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    i,
                )
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut context)
                {
                    continue;
                }
                *vector_usize::__Cr_op_index_usize_9ebea(&raw mut request.sizes, i as usize) =
                    NativeContextStats::Get(stats, context.base.ptr());
            }
            request.shared = shared;
            request.wasm_code = wasm_code;
            request.wasm_metadata = wasm_metadata;
            list_Request::push_back(&raw mut (*this).done_, &raw mut request);
        }
        Self::ScheduleReportingTask(this);
    }

    pub unsafe fn ScheduleReportingTask(this: *mut Self) {
        if (*this).reporting_task_pending_ {
            return;
        }
        (*this).reporting_task_pending_ = true;
        {
            rt::large_temp!(t_1, __Cr_function_fn_d0930);
            rt::temp!(t_2, unique_ptr_CancelableTask);
            TaskRunner::PostTask(
                (*this).task_runner_.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_CancelableTask_9def({
                    *t_2.p() = MakeCancelableTask((*this).isolate_, {
                        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_4aa76(
                            t_1.p(),
                            MemoryMeasurement_ScheduleReportingTask_Lambda { this_: this },
                        );
                        t_1.live()
                    });
                    t_2.live()
                }),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4acbc.p() }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurement_ScheduleReportingTask_Lambda {
    pub this_: *mut MemoryMeasurement,
}

impl MemoryMeasurement_ScheduleReportingTask_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        (*(*this).this_).reporting_task_pending_ = false;
        MemoryMeasurement::ReportResults((*this).this_);
    }
}

impl MemoryMeasurement {
    pub unsafe fn IsGCTaskPending(this: *mut Self, execution: MeasureMemoryExecution) -> bool {
        if execution == measure_memory_execution::kEager {
            (*this).eager_gc_task_pending_
        } else {
            (*this).delayed_gc_task_pending_
        }
    }

    pub unsafe fn SetGCTaskPending(this: *mut Self, execution: MeasureMemoryExecution) {
        if execution == measure_memory_execution::kEager {
            (*this).eager_gc_task_pending_ = true;
        } else {
            (*this).delayed_gc_task_pending_ = true;
        }
    }

    pub unsafe fn SetGCTaskDone(this: *mut Self, execution: MeasureMemoryExecution) {
        if execution == measure_memory_execution::kEager {
            (*this).eager_gc_task_pending_ = false;
        } else {
            (*this).delayed_gc_task_pending_ = false;
        }
    }

    pub unsafe fn ScheduleGCTask(this: *mut Self, execution: MeasureMemoryExecution) {
        if execution == measure_memory_execution::kLazy {
            return;
        }
        if Self::IsGCTaskPending(this, execution) {
            return;
        }
        Self::SetGCTaskPending(this, execution);
        let mut task: unique_ptr_CancelableTask = {
            rt::large_temp!(t_1, __Cr_function_fn_d0930);
            MakeCancelableTask((*this).isolate_, {
                __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_ab144(
                    t_1.p(),
                    MemoryMeasurement_ScheduleGCTask_Lambda { this_: this, execution },
                );
                t_1.live()
            })
        };
        let _task = rt::guard(&raw mut task);
        if execution == measure_memory_execution::kEager {
            TaskRunner::PostTask(
                (*this).task_runner_.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_CancelableTask_9def(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a7434.p() }),
            );
        } else {
            TaskRunner::PostDelayedTask(
                (*this).task_runner_.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_CancelableTask_9def(&raw mut task),
                Self::NextGCTaskDelayInSeconds(this) as f64,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8f075.p() }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurement_ScheduleGCTask_Lambda {
    pub this_: *mut MemoryMeasurement,
    pub execution: MeasureMemoryExecution,
}

impl MemoryMeasurement_ScheduleGCTask_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        MemoryMeasurement::SetGCTaskDone((*this).this_, (*this).execution);
        if list_Request::empty(&raw const (*(*this).this_).received_) {
            return;
        }
        let heap = Isolate::heap((*(*this).this_).isolate_);
        if (*v8_flags.p()).incremental_marking.to_bool() {
            if IncrementalMarking::IsStopped(Heap::incremental_marking(heap)) {
                Heap::StartIncrementalMarking(
                    heap,
                    GCFlags::new_GCFlag(gc_flag::kNoFlags),
                    garbage_collection_reason::kMeasureMemory,
                    kNoGCCallbackFlags,
                    garbage_collector::MARK_COMPACTOR,
                    c"missing reason".as_ptr(),
                );
            } else {
                if (*this).execution == measure_memory_execution::kEager {
                    Heap::FinalizeIncrementalMarkingAtomically(heap, garbage_collection_reason::kMeasureMemory);
                }
                MemoryMeasurement::ScheduleGCTask((*this).this_, (*this).execution);
            }
        } else {
            Heap::CollectGarbage(
                heap,
                OLD_SPACE,
                garbage_collection_reason::kMeasureMemory,
                kNoGCCallbackFlags,
                PerformHeapLimitCheck::new(true),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
        }
    }
}

impl MemoryMeasurement {
    pub unsafe fn NextGCTaskDelayInSeconds(this: *mut Self) -> i32 {
        Self::kGCTaskDelayInSeconds.wrapping_add(RandomNumberGenerator::NextInt_i32(
            &raw mut (*this).random_number_generator_,
            Self::kGCTaskDelayInSeconds,
        ))
    }

    pub unsafe fn ReportResults(this: *mut Self) {
        while !list_Request::empty(&raw const (*this).done_) && !Isolate::is_execution_terminating((*this).isolate_) {
            let mut request = MemoryMeasurement_Request::new(list_Request::front(&raw mut (*this).done_));
            let _request = rt::guard(&raw mut request);
            list_Request::pop_front(&raw mut (*this).done_);
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
            let mut contexts = LocalVector_Context::new((*this).isolate_ as *mut crate::include::v8_isolate::Isolate);
            let _contexts = rt::guard(&raw mut contexts);
            let mut size_in_bytes = vector_usize::__Cr_new_ed013();
            let _size_in_bytes = rt::guard(&raw mut size_in_bytes);
            let contexts_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*request.contexts.op_arrow().op_arrow()).base.base,
            ));
            for i in 0..contexts_len {
                let mut raw_context = Tagged_HeapObject::new();
                if !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    request.contexts.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    i,
                )
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut raw_context)
                {
                    continue;
                }
                let context =
                    Utils::Convert_HeapObject_Context(direct_handle_HeapObject(raw_context, (*this).isolate_));
                LocalVector_Context::push_back(&raw mut contexts, context);
                vector_usize::__Cr_push_back_usize_ref_dd770(
                    &raw mut size_in_bytes,
                    vector_usize::__Cr_op_index_usize_9ebea(&raw mut request.sizes, i as usize),
                );
            }
            let this_1 = request.delegate.op_arrow();
            ((**(this_1 as *const *const crate::include::v8_statistics::MeasureMemoryDelegate_vtable))
                .MeasurementComplete)(
                this_1,
                MeasureMemoryDelegate_Result_ {
                    contexts: &span_const_Local_Context::new_LocalVector_Context_ref(&raw mut contexts),
                    sizes_in_bytes: &span_const_usize::new_vector_usize_ref(&raw mut size_in_bytes),
                    unattributed_size_in_bytes: request.shared,
                    wasm_code_size_in_bytes: request.wasm_code,
                    wasm_metadata_size_in_bytes: request.wasm_metadata,
                },
            );
            Histogram::AddSample(
                Counters::measure_memory_delay_ms(Isolate::counters((*this).isolate_)) as *mut Histogram,
                TimeDelta::InMilliseconds(&ElapsedTimer::Elapsed(&raw const request.timer)) as i32,
            );
        }
    }

    pub unsafe fn DefaultDelegate(
        isolate: *mut crate::include::v8_isolate::Isolate,
        context: Local_Context,
        promise: Local_Resolver,
        mode: MeasureMemoryMode,
    ) -> __Cr_unique_ptr_MeasureMemoryDelegate_1f441 {
        __Cr_unique_ptr_MeasureMemoryDelegate_1f441::new_6b08(
            &mut rt::scoped(make_unique_ca31(isolate, context, promise, mode)).0,
        )
    }
}

impl NativeContextStats {
    pub unsafe fn Clear(this: *mut Self) { unordered_map_usize_usize::clear(&raw mut (*this).size_by_context_); }

    pub unsafe fn Merge(this: *mut Self, other: *const Self) {
        let mut begin_1 = unordered_map_usize_usize::begin(&raw const (*other).size_by_context_);
        let end_1 = unordered_map_usize_usize::end_const(&raw const (*other).size_by_context_);
        while !op_eq___hash_map_const_iterator_1177_ref(begin_1, end_1) {
            let it: *const pair_const_usize_usize = begin_1.op_deref();
            let v_1 = (*it).second;
            let p_2 = unordered_map_usize_usize::op_index(&raw mut (*this).size_by_context_, &raw const (*it).first);
            *p_2 = (*p_2).wrapping_add(v_1);
            __hash_map_const_iterator_1177::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn IncrementExternalSize(this: *mut Self, context: usize, map: Tagged_Map, object: Tagged_HeapObject) {
        let instance_type = Map::instance_type(map.op_arrow());
        let mut external_size: usize = 0;
        if instance_type == JS_ARRAY_BUFFER_TYPE {
            let js_array_buffer = Cast_JSArrayBuffer_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug());
            if !*SharedFlag::to_bool_ref(&JSArrayBuffer::is_shared(js_array_buffer.op_arrow())) {
                // Reading the JS-visible byte length of a non-shared ArrayBuffer during
                // concurrent marking can cause a data race because the main thread may
                // update it concurrently (e.g. when materializing an on-heap TypedArray's
                // buffer, detaching, or resizing a RAB). Instead, we use the atomically
                // updated accounting length from the extension.
                let ext = JSArrayBuffer::extension(js_array_buffer.op_arrow());
                if !ext.is_null() {
                    external_size = ArrayBufferExtension::accounting_length(ext);
                }
            } else {
                // For SharedArrayBuffers, accounting_length() is always 0 (see
                // BackingStore::PerIsolateAccountingLength()), so use GetByteLength().
                external_size = JSArrayBuffer::GetByteLength(js_array_buffer.op_arrow());
            }
        } else {
            external_size = ExternalString::ExternalPayloadSize(
                Cast_ExternalString_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
            ) as usize;
        }
        let p_1 = unordered_map_usize_usize::op_index(&raw mut (*this).size_by_context_, &raw const context);
        *p_1 = (*p_1).wrapping_add(external_size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurement {
    pub received_: list_Request,
    pub processing_: list_Request,
    pub done_: list_Request,
    pub isolate_: *mut Isolate,
    pub task_runner_: shared_ptr_TaskRunner,
    pub reporting_task_pending_: bool,
    pub delayed_gc_task_pending_: bool,
    pub eager_gc_task_pending_: bool,
    pub random_number_generator_: RandomNumberGenerator,
}

impl MemoryMeasurement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr_TaskRunner::dtor(&raw mut (*this).task_runner_);
        list_Request::dtor(&raw mut (*this).done_);
        list_Request::dtor(&raw mut (*this).processing_);
        list_Request::dtor(&raw mut (*this).received_);
    }

    pub const kGCTaskDelayInSeconds: i32 = 10;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurement_Request {
    pub delegate: __Cr_unique_ptr_MeasureMemoryDelegate_1f441,
    pub contexts: Handle_WeakFixedArray,
    pub sizes: vector_usize,
    pub shared: usize,
    pub wasm_code: usize,
    pub wasm_metadata: usize,
    pub timer: ElapsedTimer,
}

impl rt::Destroy for MemoryMeasurement_Request {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryMeasurement_Request) { MemoryMeasurement_Request::dtor(this) }
}

impl MemoryMeasurement_Request {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            delegate: __Cr_unique_ptr_MeasureMemoryDelegate_1f441::new(&raw mut (*p1).delegate),
            contexts: (*p1).contexts,
            sizes: vector_usize::new_vector_usize_ref(&raw mut (*p1).sizes),
            shared: (*p1).shared,
            wasm_code: (*p1).wasm_code,
            wasm_metadata: (*p1).wasm_metadata,
            timer: (*p1).timer,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).sizes);
        __Cr_unique_ptr_MeasureMemoryDelegate_1f441::dtor(&raw mut (*this).delegate);
    }
}

// Infers the native context for some of the heap objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextInferrer {
    pub _empty: u8,
}

// Maintains mapping from native contexts to their sizes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextStats {
    pub size_by_context_: unordered_map_usize_usize,
}

impl rt::Destroy for NativeContextStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeContextStats) { NativeContextStats::dtor(this) }
}

impl NativeContextStats {
    #[inline]
    pub unsafe fn new() -> Self { Self { size_by_context_: unordered_map_usize_usize::__Cr_new_d8524() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_usize_usize::__Cr_dtor_dd96a(&raw mut (*this).size_by_context_);
    }

    #[inline]
    pub unsafe fn Get(this: *const Self, context: usize) -> usize {
        let it = unordered_map_usize_usize::find_const(&raw const (*this).size_by_context_, &raw const context);
        if op_eq___hash_map_const_iterator_1177_ref(
            it,
            unordered_map_usize_usize::end_const(&raw const (*this).size_by_context_),
        ) {
            return 0;
        }
        (*it.op_arrow()).second
    }
}
