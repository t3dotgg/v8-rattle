// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.h

use crate::lib::ostream::basic_ostream;
use crate::lib::vector::{VectorAccessorPairDirectHandleUncheckedAllocator, VectorInternalizedString, VectorJSPromise};
use crate::src::base::small_vector::{
    SmallVectorMapDirectHandleUncheckedAllocator, SmallVectorObjectDirectHandleUncheckedAllocator8,
};
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::debug::debug_wasm_objects::WasmValueObject;
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleAccessCheckInfo, DirectHandleEvaluatedSourceTextModule,
    DirectHandleEvaluatingSyntheticModule, DirectHandleFixedArrayByteArray, DirectHandleForeign,
    DirectHandleHeapNumber, DirectHandleJSProxy, DirectHandleLinkedSourceTextModule,
    DirectHandleLinkingSourceTextModule, DirectHandlePreLinkingSourceTextModule, DirectHandlePromiseReaction,
    DirectHandleSmallVector, DirectHandleString, DirectHandleUnchecked, DirectHandleUndefinedJSReceiver,
    DirectHandleUndefinedString, DirectHandleVector, Handle, HandleAccessCheckInfo, HandleBase, HandleBytecodeArray,
    HandleCell, HandleEvaluatingAsyncSourceTextModule, HandleFixedArrayByteArray, HandleLinkedSourceTextModule,
    HandleLinkingSourceTextModule, HandleScope,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo};
use crate::src::objects::arguments::AliasedArgumentsEntry;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::is_union_tagged;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::{BreakPointInfo, DebugScriptScopeInfo, ErrorStackData, StackFrameInfo};
use crate::src::objects::dictionary::{GlobalDictionary, SimpleNameDictionary, SimpleNumberDictionary};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, WeakArrayList, WeakFixedArray};
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{ArgumentsMarker, PropertyCellHole, TdzHole, TerminationException, UninitializedHole};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::{JSArray, JSArrayIterator, TemplateLiteralObject};
use crate::src::objects::js_array_buffer::JSDataViewOrRabGsabDataView;
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::js_disposable_stack::{JSAsyncDisposableStack, JSDisposableStackBase, JSSyncDisposableStack};
use crate::src::objects::js_function::{JSFunctionOrBoundFunctionOrWrappedFunction, JSWrappedFunction};
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_objects::{JSDate, JSGlobalProxy, JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpResultIndices, RegExpData, RegExpDataWrapper,
};
use crate::src::objects::js_segment_iterator::JSSegmentDataObject;
use crate::src::objects::js_temporal_objects::{JSTemporalDuration, JSTemporalPlainDateTime, JSTemporalZonedDateTime};
use crate::src::objects::js_weak_refs::WeakCell;
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::managed::{CppGCManaged, Managed};
use crate::src::objects::map::Map;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::module::{
    JSDeferredModuleNamespace, JSModuleNamespace, Module, ModuleInState,
    ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync, ModuleInStateEvaluatedSourceTextModuleLinked,
    ModuleInStateEvaluatingLinked, ModuleInStateLinkingSourceTextModule, ModuleInStateLinkingSourceTextModuleLinked,
    ModuleStatus,
};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Brief, CastTraitsJSReceiver, Object, print_brief};
use crate::src::objects::oddball::{Boolean, False, Null, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedNameDictionary, SmallOrderedNameDictionary};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::promise::PromiseReaction;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{
    OnHeapBasicBlockProfilerData, SharedFunctionInfo, UncompiledData, UncompiledDataWithPreparseData,
    UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{SourceTextModule, SourceTextModuleInfoEntry};
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqString, SeqTwoByteString, String};
use crate::src::objects::string_set::StringSet;
use crate::src::objects::struct_::{AccessorPair, ClassPositions, Tuple2};
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedNullReadOnly, TaggedObject, TaggedSmi, TaggedUndefinedReadOnly,
};
use crate::src::objects::templates::{DictionaryTemplateInfo, FunctionTemplateInfo, TemplateInfo};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    Union, UnionBytecodeArray, UnionHeapNumberBigInt, UnionHeapNumberBigInt_4, UnionHeapNumberFunctionTemplateInfo,
    UnionHeapNumberSourceTextModule, UnionJSFunctionJSGeneratorObject, UnionJSGeneratorObjectUndefined,
    UnionJSReceiver, UnionPropertyCell, UnionPrototypeInfoSmi,
};
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::wasm::wasm_objects::{
    WasmCustomMapWrapper, WasmExceptionTag, WasmFuncRef, WasmGlobalObject, WasmImportData, WasmModuleObject,
    WasmStruct, WasmTrustedInstanceData,
};

impl Handle<HeapObject> {
    /// Access a member of the T object referenced by this handle.
    ///
    /// This is actually a double dereference -- first it dereferences the Handle
    /// pointing to a Tagged<T>, and then continues through Tagged<T>::operator->.
    /// This means that this is only permitted for Tagged<T> with an operator->,
    /// i.e. for on-heap object T.
    #[inline(always)]
    pub unsafe fn arrow_heap_object(self) -> TaggedHeapObject {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.deref_heap_object()
    }

    #[inline(always)]
    pub unsafe fn deref_heap_object(self) -> TaggedHeapObject {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        TaggedHeapObject::with_ptr(*self.base.location())
    }

    /// Patches this Handle's value, in-place, with a new value. All indirect
    /// handles with the same location will see this update.
    #[inline]
    pub unsafe fn patch_value_heap_object(this: *mut Self, new_value: TaggedHeapObject) {
        *(*this).base.location = new_value.base.ptr();
    }

    /// Allocate a new handle for the object.
    /// Allocate a new handle for the object, do not canonicalize.
    #[inline(always)]
    pub unsafe fn make_heap_object(object: TaggedHeapObject, isolate: *mut Isolate) -> Self {
        Self::with_location(HandleScope::create_handle(isolate, object.base.ptr()))
    }

    #[inline(always)]
    pub unsafe fn with_object_heap_object(object: TaggedHeapObject, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate_heap_object(object: TaggedHeapObject, isolate: *mut LocalIsolate) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_and_local_heap_heap_object(object: TaggedHeapObject, local_heap: *mut LocalHeap) -> Self {
        Self {
            base: HandleBase::with_object_and_local_heap(object.base.ptr(), local_heap),
            _of: std::marker::PhantomData,
        }
    }
}

impl Handle<FieldType> {
    #[inline(always)]
    pub unsafe fn deref_field_type(self) -> Tagged<FieldType, TaggedObject> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        Tagged::<FieldType, TaggedObject>::with_ptr(*self.base.location())
    }

    #[inline(always)]
    pub unsafe fn with_object_field_type(object: Tagged<FieldType, TaggedObject>, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.base.ptr(), isolate), _of: std::marker::PhantomData }
    }
}

impl Handle<Object> {
    #[inline(always)]
    pub unsafe fn deref_object(self) -> TaggedObject {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        TaggedObject::with_o(*self.base.location())
    }

    #[inline]
    pub unsafe fn patch_value_object(this: *mut Self, new_value: TaggedObject) {
        *(*this).base.location = new_value.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn with_object_object(object: TaggedObject, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate_object(object: TaggedObject, isolate: *mut LocalIsolate) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_and_local_heap_object(object: TaggedObject, local_heap: *mut LocalHeap) -> Self {
        Self {
            base: HandleBase::with_object_and_local_heap(object.base.ptr(), local_heap),
            _of: std::marker::PhantomData,
        }
    }
}

impl Handle<Smi> {
    #[inline(always)]
    pub unsafe fn deref_smi(self) -> TaggedSmi {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        TaggedSmi::with_ptr(*self.base.location())
    }

    #[inline(always)]
    pub unsafe fn with_object_smi(object: TaggedSmi, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate_smi(object: TaggedSmi, isolate: *mut LocalIsolate) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.base.ptr(), isolate), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<FieldType> {
    #[inline(always)]
    pub unsafe fn with_object_field_type(object: Tagged<FieldType, TaggedObject>, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<FieldType>::with_object_field_type(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_field_type(self) -> Tagged<FieldType, TaggedObject> { self.handle.deref_field_type() }
}

impl DirectHandle<HeapObject> {
    #[inline(always)]
    pub unsafe fn with_object_heap_object(object: TaggedHeapObject, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<HeapObject>::with_object_heap_object(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_trusted_byte_array(handle: DirectHandle<TrustedByteArray>) -> Self {
        Self {
            handle: Handle::<HeapObject>::from_handle::<TrustedByteArray>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_receiver_union(handle: DirectHandleUndefinedJSReceiver) -> Self {
        Self {
            handle: Handle::<HeapObject>::from_handle::<Union<JSReceiver, Undefined>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_exception_tag(handle: DirectHandle<WasmExceptionTag>) -> Self {
        Self {
            handle: Handle::<HeapObject>::from_handle::<WasmExceptionTag>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_struct(handle: DirectHandle<WasmStruct>) -> Self {
        Self { handle: Handle::<HeapObject>::from_handle::<WasmStruct>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_ordered_name_dictionary(handle: Handle<OrderedNameDictionary>) -> Self {
        Self {
            handle: Handle::<HeapObject>::from_handle::<OrderedNameDictionary>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_small_ordered_name_dictionary(handle: Handle<SmallOrderedNameDictionary>) -> Self {
        Self {
            handle: Handle::<HeapObject>::from_handle::<SmallOrderedNameDictionary>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_wasm_struct(handle: Handle<WasmStruct>) -> Self {
        Self { handle: Handle::<HeapObject>::from_handle::<WasmStruct>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_heap_object(self) -> TaggedHeapObject { self.handle.deref_heap_object() }
}

impl DirectHandle<Object> {
    #[inline(always)]
    pub unsafe fn with_object_object(object: TaggedObject, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<Object>::with_object_object(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_accessor_info(handle: DirectHandle<AccessorInfo>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<AccessorInfo>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_accessor_pair(handle: DirectHandle<AccessorPair>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<AccessorPair>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_aliased_arguments_entry(handle: DirectHandle<AliasedArgumentsEntry>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<AliasedArgumentsEntry>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_array_boilerplate_description(
        handle: DirectHandle<ArrayBoilerplateDescription>,
    ) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<ArrayBoilerplateDescription>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_array_list(handle: DirectHandle<ArrayList>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<ArrayList>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_break_point_info(handle: DirectHandle<BreakPointInfo>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<BreakPointInfo>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_bytecode_wrapper(handle: DirectHandle<BytecodeWrapper>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<BytecodeWrapper>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_call_site_info(handle: DirectHandle<CallSiteInfo>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<CallSiteInfo>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_cell(handle: DirectHandle<Cell>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<Cell>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_class_positions(handle: DirectHandle<ClassPositions>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<ClassPositions>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_context(handle: DirectHandle<Context>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<Context>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_code_cache_for_testing(
        handle: DirectHandle<CppGCManaged<CodeCacheForTesting>>,
    ) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<CppGCManaged<CodeCacheForTesting>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_debug_script_scope_info(handle: DirectHandle<DebugScriptScopeInfo>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<DebugScriptScopeInfo>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_ephemeron_hash_table(handle: DirectHandle<EphemeronHashTable>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<EphemeronHashTable>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_error_stack_data(handle: DirectHandle<ErrorStackData>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<ErrorStackData>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_feedback_vector(handle: DirectHandle<FeedbackVector>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<FeedbackVector>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_field_type(handle: DirectHandle<FieldType>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<FieldType>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_heap_object(handle: DirectHandle<HeapObject>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<HeapObject>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_async_function_object(handle: DirectHandle<JSAsyncFunctionObject>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<JSAsyncFunctionObject>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_generator_object(handle: DirectHandle<JSGeneratorObject>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<JSGeneratorObject>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_message_object(handle: DirectHandle<JSMessageObject>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<JSMessageObject>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_segment_data_object(handle: DirectHandle<JSSegmentDataObject>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<JSSegmentDataObject>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_futex_managed_object_wait_list(
        handle: DirectHandle<Managed<FutexManagedObjectWaitList>>,
    ) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<Managed<FutexManagedObjectWaitList>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_mega_dom_handler(handle: DirectHandle<MegaDomHandler>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<MegaDomHandler>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_object_boilerplate_description(
        handle: DirectHandle<ObjectBoilerplateDescription>,
    ) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<ObjectBoilerplateDescription>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_on_heap_basic_block_profiler_data(
        handle: DirectHandle<OnHeapBasicBlockProfilerData>,
    ) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<OnHeapBasicBlockProfilerData>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_primitive_heap_object(handle: DirectHandle<PrimitiveHeapObject>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<PrimitiveHeapObject>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_property_cell(handle: DirectHandle<PropertyCell>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<PropertyCell>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_null_read_only(handle: DirectHandle<ReadOnly<Null>>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<ReadOnly<Null>>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_regexp_data_wrapper(handle: DirectHandle<RegExpDataWrapper>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<RegExpDataWrapper>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_scope_info(handle: DirectHandle<ScopeInfo>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<ScopeInfo>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module(handle: DirectHandle<SourceTextModule>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<SourceTextModule>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_info_entry(
        handle: DirectHandle<SourceTextModuleInfoEntry>,
    ) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<SourceTextModuleInfoEntry>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_stack_frame_info(handle: DirectHandle<StackFrameInfo>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<StackFrameInfo>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_string_set(handle: DirectHandle<StringSet>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<StringSet>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_template_info(handle: DirectHandle<TemplateInfo>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<TemplateInfo>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_tuple2(handle: DirectHandle<Tuple2>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<Tuple2>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi_union(handle: DirectHandleForeign) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<Union<Smi, Foreign>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi_union_2(handle: DirectHandle<UnionHeapNumberFunctionTemplateInfo>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<UnionHeapNumberFunctionTemplateInfo>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi_union_3(handle: DirectHandle<UnionHeapNumberSourceTextModule>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<UnionHeapNumberSourceTextModule>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_numeric(handle: DirectHandle<UnionHeapNumberBigInt_4>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<UnionHeapNumberBigInt_4>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_number(handle: DirectHandleHeapNumber) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi_union_4(handle: DirectHandlePromiseReaction) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<Union<Smi, PromiseReaction>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_string(handle: DirectHandleUndefinedString) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<Union<String, Undefined>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_symbol_union(handle: DirectHandle<UnionJSReceiver>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<UnionJSReceiver>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_custom_map_wrapper(handle: DirectHandle<WasmCustomMapWrapper>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<WasmCustomMapWrapper>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_func_ref(handle: DirectHandle<WasmFuncRef>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<WasmFuncRef>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_module_object(handle: DirectHandle<WasmModuleObject>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<WasmModuleObject>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_value_object(handle: DirectHandle<WasmValueObject>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<WasmValueObject>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_weak_array_list(handle: DirectHandle<WeakArrayList>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<WeakArrayList>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_weak_cell(handle: DirectHandle<WeakCell>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<WeakCell>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_weak_fixed_array(handle: DirectHandle<WeakFixedArray>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<WeakFixedArray>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_accessor_info(handle: Handle<AccessorInfo>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<AccessorInfo>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_arguments_marker(handle: Handle<ArgumentsMarker>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<ArgumentsMarker>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_boolean(handle: Handle<Boolean>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<Boolean>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_cell(handle: Handle<Cell>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<Cell>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_false(handle: Handle<False>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<False>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_heap_object(handle: Handle<HeapObject>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<HeapObject>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_instruction_stream(handle: Handle<InstructionStream>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<InstructionStream>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_date(handle: Handle<JSDate>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<JSDate>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_global_proxy(handle: Handle<JSGlobalProxy>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<JSGlobalProxy>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_promise(handle: Handle<JSPromise>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<JSPromise>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_name(handle: Handle<Name>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<Name>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_property_cell_hole(handle: Handle<PropertyCellHole>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<PropertyCellHole>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_shared_function_info(handle: Handle<SharedFunctionInfo>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<SharedFunctionInfo>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_tdz_hole(handle: Handle<TdzHole>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<TdzHole>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_termination_exception(handle: Handle<TerminationException>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<TerminationException>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_uninitialized_heap_number(handle: Handle<UninitializedHeapNumber>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<UninitializedHeapNumber>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_uninitialized_hole(handle: Handle<UninitializedHole>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<UninitializedHole>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union(handle: HandleCell) -> Self {
        Self { handle: Handle::<Object>::from_handle::<Union<Smi, Cell>>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_2(handle: Handle<UnionHeapNumberFunctionTemplateInfo>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<UnionHeapNumberFunctionTemplateInfo>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_4(handle: Handle<UnionPrototypeInfoSmi>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<UnionPrototypeInfoSmi>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_object(self) -> TaggedObject { self.handle.deref_object() }

    #[inline(always)]
    pub unsafe fn address(self) -> usize { self.handle.base.address() }
}

impl DirectHandle<ReadOnly<Null>> {
    #[inline(always)]
    pub unsafe fn with_object_null(object: TaggedNullReadOnly, isolate: *mut Isolate) -> Self {
        Self {
            handle: Handle::<ReadOnly<Null>>::with_object_read_only_tagged(object, isolate),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<ReadOnly<Undefined>> {
    #[inline(always)]
    pub unsafe fn with_object_undefined(object: TaggedUndefinedReadOnly, isolate: *mut Isolate) -> Self {
        Self {
            handle: Handle::<ReadOnly<Undefined>>::with_object_read_only_tagged(object, isolate),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<Smi> {
    #[inline(always)]
    pub unsafe fn with_object_smi(object: TaggedSmi, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<Smi>::with_object_smi(object, isolate), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_smi(self) -> TaggedSmi { self.handle.deref_smi() }
}

impl DirectHandle<FixedArray> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_global_dictionary(handle: DirectHandle<GlobalDictionary>) -> Self {
        Self {
            handle: Handle::<FixedArray>::from_handle::<GlobalDictionary>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_simple_name_dictionary(handle: DirectHandle<SimpleNameDictionary>) -> Self {
        Self {
            handle: Handle::<FixedArray>::from_handle::<SimpleNameDictionary>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_simple_number_dictionary(handle: DirectHandle<SimpleNumberDictionary>) -> Self {
        Self {
            handle: Handle::<FixedArray>::from_handle::<SimpleNumberDictionary>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<JSArray> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_regexp_result_indices(handle: DirectHandle<JSRegExpResultIndices>) -> Self {
        Self {
            handle: Handle::<JSArray>::from_handle::<JSRegExpResultIndices>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_template_literal_object(handle: Handle<TemplateLiteralObject>) -> Self {
        Self { handle: Handle::<JSArray>::from_handle::<TemplateLiteralObject>(handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<JSDisposableStackBase> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_async_disposable_stack(handle: DirectHandle<JSAsyncDisposableStack>) -> Self {
        Self {
            handle: Handle::<JSDisposableStackBase>::from_handle::<JSAsyncDisposableStack>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_sync_disposable_stack(handle: DirectHandle<JSSyncDisposableStack>) -> Self {
        Self {
            handle: Handle::<JSDisposableStackBase>::from_handle::<JSSyncDisposableStack>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_async_disposable_stack(handle: Handle<JSAsyncDisposableStack>) -> Self {
        Self {
            handle: Handle::<JSDisposableStackBase>::from_handle::<JSAsyncDisposableStack>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_sync_disposable_stack(handle: Handle<JSSyncDisposableStack>) -> Self {
        Self {
            handle: Handle::<JSDisposableStackBase>::from_handle::<JSSyncDisposableStack>(handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<JSFunctionOrBoundFunctionOrWrappedFunction> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_wrapped_function(handle: DirectHandle<JSWrappedFunction>) -> Self {
        Self {
            handle: Handle::<JSFunctionOrBoundFunctionOrWrappedFunction>::from_handle::<JSWrappedFunction>(
                handle.handle,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<JSModuleNamespace> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_deferred_module_namespace(
        handle: DirectHandle<JSDeferredModuleNamespace>,
    ) -> Self {
        Self {
            handle: Handle::<JSModuleNamespace>::from_handle::<JSDeferredModuleNamespace>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<JSReceiver> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array_iterator(handle: DirectHandle<JSArrayIterator>) -> Self {
        Self {
            handle: Handle::<JSReceiver>::from_handle::<JSArrayIterator>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_data_view_or_rab_gsab_data_view(
        handle: DirectHandle<JSDataViewOrRabGsabDataView>,
    ) -> Self {
        Self {
            handle: Handle::<JSReceiver>::from_handle::<JSDataViewOrRabGsabDataView>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_date(handle: DirectHandle<JSDate>) -> Self {
        Self { handle: Handle::<JSReceiver>::from_handle::<JSDate>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_raw_json(handle: DirectHandle<JSRawJson>) -> Self {
        Self { handle: Handle::<JSReceiver>::from_handle::<JSRawJson>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_duration(handle: DirectHandle<JSTemporalDuration>) -> Self {
        Self {
            handle: Handle::<JSReceiver>::from_handle::<JSTemporalDuration>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_date_time(
        handle: DirectHandle<JSTemporalPlainDateTime>,
    ) -> Self {
        Self {
            handle: Handle::<JSReceiver>::from_handle::<JSTemporalPlainDateTime>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_zoned_date_time(
        handle: DirectHandle<JSTemporalZonedDateTime>,
    ) -> Self {
        Self {
            handle: Handle::<JSReceiver>::from_handle::<JSTemporalZonedDateTime>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_object_union(handle: DirectHandleJSProxy) -> Self {
        Self {
            handle: Handle::<JSReceiver>::from_handle::<Union<JSObject, JSProxy>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_regexp(handle: Handle<JSRegExp>) -> Self {
        Self { handle: Handle::<JSReceiver>::from_handle::<JSRegExp>(handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<Map> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_interceptor_map(handle: DirectHandle<JSInterceptorMap>) -> Self {
        Self { handle: Handle::<Map>::from_handle::<JSInterceptorMap>(handle.handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_in_state(
        handle: DirectHandleEvaluatedSourceTextModule,
    ) -> Self {
        Self {
            handle: Handle::<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>::from_handle::<
                ModuleInState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>,
            >(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<ModuleInStateEvaluatingLinked> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_in_state(
        handle: DirectHandleLinkedSourceTextModule,
    ) -> Self {
        Self {
            handle: Handle::<ModuleInStateEvaluatingLinked>::from_handle::<
                ModuleInState<SourceTextModule, { ModuleStatus::Linked as i32 }>,
            >(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<Module> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_module(
        handle: DirectHandlePreLinkingSourceTextModule,
    ) -> Self {
        Self {
            handle: Handle::<Module>::from_handle::<ModuleInState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>>(
                handle.handle,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_synthetic_module(handle: DirectHandleEvaluatingSyntheticModule) -> Self {
        Self {
            handle: Handle::<Module>::from_handle::<ModuleInState<SyntheticModule, { ModuleStatus::Evaluating as i32 }>>(
                handle.handle,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_synthetic_module(handle: Handle<SyntheticModule>) -> Self {
        Self { handle: Handle::<Module>::from_handle::<SyntheticModule>(handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<RegExpData> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_atom_regexp_data(handle: DirectHandle<AtomRegExpData>) -> Self {
        Self {
            handle: Handle::<RegExpData>::from_handle::<AtomRegExpData>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_ir_regexp_data(handle: DirectHandle<IrRegExpData>) -> Self {
        Self { handle: Handle::<RegExpData>::from_handle::<IrRegExpData>(handle.handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<SourceTextModule> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module(
        handle: DirectHandleLinkingSourceTextModule,
    ) -> Self {
        Self {
            handle: Handle::<SourceTextModule>::from_handle::<
                ModuleInState<SourceTextModule, { ModuleStatus::Linking as i32 }>,
            >(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_source_text_module(
        handle: HandleEvaluatingAsyncSourceTextModule,
    ) -> Self {
        Self {
            handle: Handle::<SourceTextModule>::from_handle::<
                ModuleInState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
            >(handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<String> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_string(handle: DirectHandle<SeqString>) -> Self {
        Self { handle: Handle::<String>::from_handle::<SeqString>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_seq_one_byte_string(handle: Handle<SeqOneByteString>) -> Self {
        Self { handle: Handle::<String>::from_handle::<SeqOneByteString>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_seq_two_byte_string(handle: Handle<SeqTwoByteString>) -> Self {
        Self { handle: Handle::<String>::from_handle::<SeqTwoByteString>(handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<TemplateInfo> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_dictionary_template_info(handle: DirectHandle<DictionaryTemplateInfo>) -> Self {
        Self {
            handle: Handle::<TemplateInfo>::from_handle::<DictionaryTemplateInfo>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<TrustedObject> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_import_data(handle: DirectHandle<WasmImportData>) -> Self {
        Self {
            handle: Handle::<TrustedObject>::from_handle::<WasmImportData>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_trusted_instance_data(handle: DirectHandle<WasmTrustedInstanceData>) -> Self {
        Self {
            handle: Handle::<TrustedObject>::from_handle::<WasmTrustedInstanceData>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<UncompiledData> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_with_preparse_data(
        handle: DirectHandle<UncompiledDataWithPreparseData>,
    ) -> Self {
        Self {
            handle: Handle::<UncompiledData>::from_handle::<UncompiledDataWithPreparseData>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_with_preparse_data_and_job(
        handle: DirectHandle<UncompiledDataWithPreparseDataAndJob>,
    ) -> Self {
        Self {
            handle: Handle::<UncompiledData>::from_handle::<UncompiledDataWithPreparseDataAndJob>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_without_preparse_data(
        handle: DirectHandle<UncompiledDataWithoutPreparseData>,
    ) -> Self {
        Self {
            handle: Handle::<UncompiledData>::from_handle::<UncompiledDataWithoutPreparseData>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_without_preparse_data_with_job(
        handle: DirectHandle<UncompiledDataWithoutPreparseDataWithJob>,
    ) -> Self {
        Self {
            handle: Handle::<UncompiledData>::from_handle::<UncompiledDataWithoutPreparseDataWithJob>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandleFixedArrayByteArray {
    #[inline(always)]
    pub unsafe fn from_direct_handle_byte_array(handle: DirectHandle<ByteArray>) -> Self {
        Self {
            handle: HandleFixedArrayByteArray::from_handle::<ByteArray>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<UnionBytecodeArray> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_bytecode_array(handle: DirectHandle<BytecodeArray>) -> Self {
        Self {
            handle: Handle::<UnionBytecodeArray>::from_handle::<BytecodeArray>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_bytecode_array(handle: Handle<BytecodeArray>) -> Self {
        Self {
            handle: Handle::<UnionBytecodeArray>::from_handle::<BytecodeArray>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_code_union(handle: HandleBytecodeArray) -> Self {
        Self {
            handle: Handle::<UnionBytecodeArray>::from_handle::<Union<Code, BytecodeArray>>(handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<UnionHeapNumberBigInt> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_function_or_bound_function_or_wrapped_function(
        handle: DirectHandle<JSFunctionOrBoundFunctionOrWrappedFunction>,
    ) -> Self {
        Self {
            handle: Handle::<UnionHeapNumberBigInt>::from_handle::<JSFunctionOrBoundFunctionOrWrappedFunction>(
                handle.handle,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_undefined_union(handle: DirectHandleString) -> Self {
        Self {
            handle: Handle::<UnionHeapNumberBigInt>::from_handle::<Union<Undefined, String>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_global_object(handle: DirectHandle<WasmGlobalObject>) -> Self {
        Self {
            handle: Handle::<UnionHeapNumberBigInt>::from_handle::<WasmGlobalObject>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandleAccessCheckInfo {
    #[inline(always)]
    pub unsafe fn from_direct_handle_access_check_info(handle: DirectHandle<AccessCheckInfo>) -> Self {
        Self {
            handle: HandleAccessCheckInfo::from_handle::<AccessCheckInfo>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<UnionJSGeneratorObjectUndefined> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_bound_function_union(
        handle: DirectHandle<UnionJSFunctionJSGeneratorObject>,
    ) -> Self {
        Self {
            handle: Handle::<UnionJSGeneratorObjectUndefined>::from_handle::<UnionJSFunctionJSGeneratorObject>(
                handle.handle,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<Context> {
    #[inline(always)]
    pub unsafe fn from_handle_native_context(handle: Handle<NativeContext>) -> Self {
        Self { handle: Handle::<Context>::from_handle::<NativeContext>(handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<JSObject> {
    #[inline(always)]
    pub unsafe fn from_handle_js_collator(handle: Handle<JSCollator>) -> Self {
        Self { handle: Handle::<JSObject>::from_handle::<JSCollator>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_jsv8_break_iterator(handle: Handle<JSV8BreakIterator>) -> Self {
        Self { handle: Handle::<JSObject>::from_handle::<JSV8BreakIterator>(handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<JSWeakCollection> {
    #[inline(always)]
    pub unsafe fn from_handle_js_weak_map(handle: Handle<JSWeakMap>) -> Self {
        Self { handle: Handle::<JSWeakCollection>::from_handle::<JSWeakMap>(handle), _of: std::marker::PhantomData }
    }
}

impl DirectHandle<ModuleInStateEvaluatedSourceTextModuleLinked> {
    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_source_text_module_in_state_linked(
        handle: HandleLinkedSourceTextModule,
    ) -> Self {
        Self {
            handle: Handle::<ModuleInStateEvaluatedSourceTextModuleLinked>::from_handle::<
                ModuleInState<SourceTextModule, { ModuleStatus::Linked as i32 }>,
            >(handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<ModuleInStateLinkingSourceTextModuleLinked> {
    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_source_text_module_in_state_pre_linking(
        handle: HandleLinkingSourceTextModule,
    ) -> Self {
        Self {
            handle: Handle::<ModuleInStateLinkingSourceTextModuleLinked>::from_handle::<
                ModuleInState<SourceTextModule, { ModuleStatus::Linking as i32 }>,
            >(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_source_text_module_in_state_pre_linking_2(
        handle: Handle<ModuleInStateLinkingSourceTextModule>,
    ) -> Self {
        Self {
            handle: Handle::<ModuleInStateLinkingSourceTextModuleLinked>::from_handle::<
                ModuleInStateLinkingSourceTextModule,
            >(handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<UnionHeapNumberFunctionTemplateInfo> {
    #[inline(always)]
    pub unsafe fn from_handle_function_template_info(handle: Handle<FunctionTemplateInfo>) -> Self {
        Self {
            handle: Handle::<UnionHeapNumberFunctionTemplateInfo>::from_handle::<FunctionTemplateInfo>(handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandleVector<AccessorPair> {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            backing: VectorAccessorPairDirectHandleUncheckedAllocator::new_move(&raw mut (*p1).backing),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorAccessorPairDirectHandleUncheckedAllocator::assign_move(&raw mut (*this).backing, &raw mut (*p1).backing);
        this
    }
}

impl DirectHandleVector<JSPromise> {
    #[inline]
    pub unsafe fn index_const(this: *const Self, n: usize) -> *const DirectHandle<JSPromise> {
        VectorJSPromise::index_const(&raw const (*this).backing, n) as *const DirectHandle<JSPromise>
    }
}

impl DirectHandleVector<InternalizedString> {
    #[inline]
    pub unsafe fn emplace_back_internalized_string(this: *mut Self, args: DirectHandle<InternalizedString>) {
        VectorInternalizedString::push_back_move_move(
            &raw mut (*this).backing,
            DirectHandleUnchecked::<InternalizedString>::from_direct_handle(args),
        );
    }
}

impl DirectHandleSmallVector<Map, 4> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        SmallVectorMapDirectHandleUncheckedAllocator::empty(&raw const (*this).backing)
    }
}

impl DirectHandleSmallVector<Object, 8> {
    #[inline]
    pub unsafe fn emplace_back_string(this: *mut Self, args: *mut DirectHandle<String>) {
        SmallVectorObjectDirectHandleUncheckedAllocator8::emplace_back_object(&raw mut (*this).backing, args);
    }
}

impl Handle<ReadOnly<Undefined>> {
    #[inline(always)]
    pub unsafe fn with_object_local_isolate_undefined(
        object: TaggedUndefinedReadOnly,
        isolate: *mut LocalIsolate,
    ) -> Self {
        Self {
            base: HandleBase::with_object_local_isolate(object.base.base.base.ptr(), isolate),
            _of: std::marker::PhantomData,
        }
    }
}

#[inline]
pub unsafe fn print_heap_object(os: *mut basic_ostream, handle: Handle<HeapObject>) -> *mut basic_ostream {
    print_brief(os, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(handle.deref_heap_object().base))
}

#[inline]
pub unsafe fn print_object(os: *mut basic_ostream, handle: Handle<Object>) -> *mut basic_ostream {
    print_brief(os, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(handle.deref_object().base))
}

#[inline]
pub unsafe fn print_map(os: *mut basic_ostream, handle: Handle<UnionPropertyCell>) -> *mut basic_ostream {
    print_brief(os, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(handle.deref_2().base.base))
}

#[inline]
pub unsafe fn is(value: DirectHandle<UnionHeapNumberBigInt>) -> bool {
    is_union_tagged::<UnionHeapNumberBigInt, TaggedObject, JSReceiver, CastTraitsJSReceiver, ()>(value.deref_3())
}

impl HandleScope {
    /// Closes the HandleScope (invalidating all handles
    /// created in the scope of the HandleScope) and returns
    /// a Handle backed by the parent scope holding the
    /// value of the argument handle.
    ///
    /// TODO(42203211): When direct handles are enabled, the version with
    /// HandleType = DirectHandle does not need to be called, as it simply
    /// closes the scope (which is done by the scope's destructor anyway)
    /// and returns its parameter. This will be cleaned up after direct
    /// handles ship.
    pub unsafe fn close_and_escape_heap_object(
        this: *mut Self,
        handle_value: DirectHandle<HeapObject>,
    ) -> DirectHandle<HeapObject> {
        let current = Isolate::handle_scope_data((*this).isolate);
        let value = handle_value.deref_heap_object();
        // Throw away all handles in the current scope.
        Self::close_scope((*this).isolate, (*this).prev_next, (*this).prev_limit);
        // Allocate one handle in the parent scope.
        let result = DirectHandle::<HeapObject>::with_object_heap_object(value, (*this).isolate);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next = (*current).next;
        (*this).prev_limit = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn close_and_escape_object_direct_handle(
        this: *mut Self,
        handle_value: DirectHandle<Object>,
    ) -> DirectHandle<Object> {
        let current = Isolate::handle_scope_data((*this).isolate);
        let value = handle_value.deref_object();
        // Throw away all handles in the current scope.
        Self::close_scope((*this).isolate, (*this).prev_next, (*this).prev_limit);
        // Allocate one handle in the parent scope.
        let result = DirectHandle::<Object>::with_object_object(value, (*this).isolate);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next = (*current).next;
        (*this).prev_limit = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn close_and_escape_object_handle(this: *mut Self, handle_value: Handle<Object>) -> Handle<Object> {
        let current = Isolate::handle_scope_data((*this).isolate);
        let value = handle_value.deref_object();
        // Throw away all handles in the current scope.
        Self::close_scope((*this).isolate, (*this).prev_next, (*this).prev_limit);
        // Allocate one handle in the parent scope.
        let result = Handle::<Object>::with_object_object(value, (*this).isolate);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next = (*current).next;
        (*this).prev_limit = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn close_and_escape_js_any_direct_handle(
        this: *mut Self,
        handle_value: DirectHandle<UnionHeapNumberBigInt>,
    ) -> DirectHandle<UnionHeapNumberBigInt> {
        let current = Isolate::handle_scope_data((*this).isolate);
        let value = handle_value.deref_3();
        // Throw away all handles in the current scope.
        Self::close_scope((*this).isolate, (*this).prev_next, (*this).prev_limit);
        // Allocate one handle in the parent scope.
        let result = DirectHandle::<UnionHeapNumberBigInt>::with_object_tagged_2(value, (*this).isolate);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next = (*current).next;
        (*this).prev_limit = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn close_and_escape_js_any_handle(
        this: *mut Self,
        handle_value: Handle<UnionHeapNumberBigInt>,
    ) -> Handle<UnionHeapNumberBigInt> {
        let current = Isolate::handle_scope_data((*this).isolate);
        let value = handle_value.deref_3();
        // Throw away all handles in the current scope.
        Self::close_scope((*this).isolate, (*this).prev_next, (*this).prev_limit);
        // Allocate one handle in the parent scope.
        let result = Handle::<UnionHeapNumberBigInt>::with_object_tagged_2(value, (*this).isolate);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next = (*current).next;
        (*this).prev_limit = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }
}
