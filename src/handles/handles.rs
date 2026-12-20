// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.cc, src/handles/handles.h

use crate::include::v8_handle_base::{StackAllocated, no_checking_tag};
use crate::include::v8_internal::{HandleScopeData, WrappedIterator};
use crate::include::v8_maybe::{Dtor, New, NewWithZone, OpAssign};
use crate::lib::absl::types::internal::span::Data;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::ostream::ostream;
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::utility::swap_mut;
use crate::lib::vector::{
    VectorAccessorPairDirectHandleUnchecked, VectorConstructTransaction, VectorInternalizedString, VectorJSPromise,
    vector,
};
use crate::src::api::api;
use crate::src::api::api::Utils;
use crate::src::ast::{ast, modules};
use crate::src::base::{hashing, small_vector};
use crate::src::base::hashing::hash;
use crate::src::base::small_map::Call;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::string_format::OpShl;
use crate::src::builtins::builtins_intl;
use crate::src::builtins::builtins_intl::Deref;
use crate::src::codegen::compiler;
use crate::src::debug::debug_wasm_objects::WasmValueObject;
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handle_scope_implementer::{HANDLE_BLOCK_SIZE, HandleScopeImplementer};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::heap::factory_base;
use crate::src::heap::factory_base::IndirectHandle;
use crate::src::heap::heap_layout::AllowFrom;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::casting;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::AliasedArgumentsEntry;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{AllowFromModule, UncheckedCast, is_union_tagged};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::{BreakPointInfo, DebugScriptScopeInfo, ErrorStackData, StackFrameInfo};
use crate::src::objects::dictionary::{
    GlobalDictionary, NameDictionary, NumberDictionary, SimpleNameDictionary, SimpleNumberDictionary,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, WeakArrayList, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{
    ArgumentsMarker, PropertyCellHole, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::{JSArray, JSArrayIterator, TemplateLiteralObject};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_collection::{JSMap, JSSet, JSWeakCollection, JSWeakMap};
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
use crate::src::objects::js_disposable_stack::{JSAsyncDisposableStack, JSDisposableStackBase, JSSyncDisposableStack};
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, JSWrappedFunction,
};
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{
    JSDate, JSGlobalObject, JSGlobalProxy, JSMessageObject, JSObject, JSPrimitiveWrapper, JSReceiver,
};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpResultIndices, RegExpData, RegExpDataWrapper,
};
use crate::src::objects::js_segment_iterator::JSSegmentDataObject;
use crate::src::objects::js_temporal_objects::{
    JSTemporalDuration, JSTemporalInstant, JSTemporalPlainDate, JSTemporalPlainDateTime, JSTemporalPlainMonthDay,
    JSTemporalPlainTime, JSTemporalPlainYearMonth, JSTemporalZonedDateTime,
};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
};
use crate::src::objects::managed::{CppGCManaged, Managed};
use crate::src::objects::map::Map;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::module::{
    CastTraitsInState, InState, InState2, InState3, InStateLinked, InState_2, JSDeferredModuleNamespace,
    JSModuleNamespace, Module, ModuleStatus,
};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Brief, Object, print_brief};
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedNameDictionary, SmallOrderedNameDictionary};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::promise::PromiseReaction;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{
    OnHeapBasicBlockProfilerData, SharedFunctionInfo, UncompiledData, UncompiledDataWithPreparseData,
    UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{SourceTextModule, SourceTextModuleInfoEntry};
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqString, SeqTwoByteString, String};
use crate::src::objects::string_set::StringSet;
use crate::src::objects::struct_::{AccessorPair, ClassPositions, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion,
};
use crate::src::objects::templates::{DictionaryTemplateInfo, FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfo};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    JSAny, JSCallable, JSPrototype, Number, Numeric, Union, Union3, Union4, UnionContextCell, UnionJSFunction,
    UnionJSProxyJSGeneratorObject, UnionStringFunctionTemplateInfo, UnionStringSourceTextModule,
};
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::utils::detachable_vector::{DetachableVector, DetachableVectorBase};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmCustomMapWrapper, WasmExceptionPackage, WasmExceptionTag, WasmExportedFunction,
    WasmFuncRef, WasmGlobalObject, WasmImportData, WasmInstanceObject, WasmMemoryObject, WasmModuleObject, WasmNull,
    WasmStruct, WasmTagObject, WasmTrustedInstanceData,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::src::interpreter::bytecode_generator;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::{ConsString, ExternalString};

/// ----------------------------------------------------------------------------
/// Base class for Handle instantiations. Don't use directly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleBase {
    /// This uses type Address* as opposed to a pointer type to a typed
    /// wrapper class, because it doesn't point to instances of such a
    /// wrapper class. Design overview:
    /// https://docs.google.com/document/d/1_w49sakC1XM1OptjTurBDqO86NE16FH8LwbeUAtrbCo
    pub location: *mut usize,
}

impl HandleBase {
    #[inline(always)]
    pub unsafe fn is_identical_to<T: Copy>(self, that: DirectHandle<T>) -> bool {
        self.is_identical_to_handle_base(that.handle.base)
    }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.location.is_null() }

    /// Returns the raw address where this handle is stored. This should only be
    /// used for hashing handles; do not ever try to dereference it.
    #[inline(always)]
    pub unsafe fn address(self) -> usize { self.location as usize }

    /// Returns the address to where the raw pointer is stored.
    /// TODO(leszeks): This should probably be a const Address*, to encourage using
    /// PatchValue for modifying the handle's value.
    #[inline(always)]
    pub unsafe fn location(self) -> *mut usize { self.location }

    #[inline(always)]
    pub unsafe fn repr(self) -> *mut usize { self.location }

    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { location } }
}

/// ----------------------------------------------------------------------------
/// A Handle provides a reference to an object that survives relocation by
/// the garbage collector.
///
/// Handles are only valid within a HandleScope. When a handle is created
/// for an object a cell is allocated in the current HandleScope.
///
/// Also note that Handles do not provide default equality comparison or hashing
/// operators on purpose. Such operators would be misleading, because intended
/// semantics is ambiguous between Handle location and object identity. Instead
/// use either {is_identical_to} or {location} explicitly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle<T> {
    pub base: HandleBase,
    pub _of: PhantomData<T>,
}

pub type HandleLinked = Handle<
    InState3<
        Module,
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluated as i32 },
        { ModuleStatus::EvaluatedError as i32 },
    >,
>;

pub type HandleEvaluatingAsync = Handle<
    InState3<
        SourceTextModule,
        { ModuleStatus::EvaluatingAsync as i32 },
        { ModuleStatus::Evaluating as i32 },
        { ModuleStatus::Evaluated as i32 },
    >,
>;

pub type HandleLinking = Handle<
    InState_2<
        SourceTextModule,
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluating as i32 },
    >,
>;

pub type HandlePreLinkingSourceTextModule = Handle<
    InState_2<
        SourceTextModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

pub type HandlePreLinkingSyntheticModule = Handle<
    InState_2<
        SyntheticModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

pub type HandleMap = Handle<Union4<JSReceiver, Map, Tuple2, TheHole>>;

pub type HandleSwissNameDictionary = Handle<Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>>;

pub type HandleUndefined = Handle<Union4<Smi, Undefined, HeapNumber, BigInt>>;

/// Provide function object for location equality comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleEqualTo<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> HandleEqualTo<T> {
    #[inline(always)]
    pub unsafe fn call(self, lhs: Handle<T>, rhs: Handle<T>) -> bool { lhs.equals(rhs) }
}

/// Provide function object for location hashing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleHash<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> HandleHash<T> {
    #[inline(always)]
    pub unsafe fn call(self, handle: Handle<T>) -> usize { rt::zeroed!(hash<usize>).call(handle.base.address()) }
}

impl<T: Copy> Handle<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(ptr::null_mut()), _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn with_location(location: *mut usize) -> Self {
        Self { base: HandleBase::new(location), _of: PhantomData }
    }

    /// Constructor for handling automatic up casting.
    /// Ex. Handle<JSFunction> can be passed when Handle<Object> is expected.
    #[inline(always)]
    pub unsafe fn from_handle<S: Copy>(handle: Handle<S>) -> Self { Self { base: handle.base, _of: PhantomData } }

    /// Access a member of the T object referenced by this handle.
    ///
    /// This is actually a double dereference -- first it dereferences the Handle
    /// pointing to a Tagged<T>, and then continues through Tagged<T>::operator->.
    /// This means that this is only permitted for Tagged<T> with an operator->,
    /// i.e. for on-heap object T.
    #[inline(always)]
    pub unsafe fn arrow(self) -> Tagged<T> {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.deref()
    }

    #[inline(always)]
    pub unsafe fn arrow_2(self) -> TaggedUnion<T> {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.deref_3()
    }

    #[inline(always)]
    pub unsafe fn deref(self) -> Tagged<T> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        Tagged::with_ptr(*self.base.location())
    }

    #[inline(always)]
    pub unsafe fn deref_3(self) -> TaggedUnion<T> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        TaggedUnion::with_ptr_2(*self.base.location())
    }

    #[inline(always)]
    pub unsafe fn deref_2(self) -> TaggedUnion<T, TaggedObject> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        TaggedUnion::with_ptr_2(*self.base.location())
    }

    /// Consider declaring values that contain empty handles as
    /// MaybeHandle to force validation before being used as handles.
    #[inline]
    pub unsafe fn null() -> Self { Self::new() }

    /// Location equality.
    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.base.address() == other.base.address() }

    /// Patches this Handle's value, in-place, with a new value. All indirect
    /// handles with the same location will see this update.
    #[inline]
    pub unsafe fn patch_value(this: *mut Self, new_value: Tagged<T>) {
        *(*this).base.location = new_value.base.base.ptr();
    }

    /// Allocate a new handle for the object.
    /// Allocate a new handle for the object, do not canonicalize.
    #[inline(always)]
    pub unsafe fn make(object: Tagged<T>, isolate: *mut Isolate) -> Self {
        Self::with_location(HandleScope::create_handle(isolate, object.base.base.ptr()))
    }

    #[inline(always)]
    pub unsafe fn with_object(object: Tagged<T>, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_tagged_2(object: TaggedUnion<T>, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_tagged(object: TaggedUnion<T, TaggedObject>, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate(object: Tagged<T>, isolate: *mut LocalIsolate) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.base.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_and_local_heap(object: Tagged<T>, local_heap: *mut LocalHeap) -> Self {
        Self { base: HandleBase::with_object_and_local_heap(object.base.base.ptr(), local_heap), _of: PhantomData }
    }
}

impl Handle<HeapObject> {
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

    #[inline]
    pub unsafe fn patch_value_heap_object(this: *mut Self, new_value: TaggedHeapObject) {
        *(*this).base.location = new_value.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn make_heap_object(object: TaggedHeapObject, isolate: *mut Isolate) -> Self {
        Self::with_location(HandleScope::create_handle(isolate, object.base.ptr()))
    }

    #[inline(always)]
    pub unsafe fn with_object_heap_object(object: TaggedHeapObject, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate_heap_object(object: TaggedHeapObject, isolate: *mut LocalIsolate) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_and_local_heap_heap_object(object: TaggedHeapObject, local_heap: *mut LocalHeap) -> Self {
        Self { base: HandleBase::with_object_and_local_heap(object.base.ptr(), local_heap), _of: PhantomData }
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
        Tagged::with_ptr(*self.base.location())
    }

    #[inline(always)]
    pub unsafe fn with_object_field_type(object: Tagged<FieldType, TaggedObject>, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.base.ptr(), isolate), _of: PhantomData }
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
        TaggedObject::with_usize(*self.base.location())
    }

    #[inline]
    pub unsafe fn patch_value_object(this: *mut Self, new_value: TaggedObject) {
        *(*this).base.location = new_value.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn with_object_object(object: TaggedObject, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate_object(object: TaggedObject, isolate: *mut LocalIsolate) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_and_local_heap_object(object: TaggedObject, local_heap: *mut LocalHeap) -> Self {
        Self { base: HandleBase::with_object_and_local_heap(object.base.ptr(), local_heap), _of: PhantomData }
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
        Self { base: HandleBase::with_object(object.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate_smi(object: TaggedSmi, isolate: *mut LocalIsolate) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.base.ptr(), isolate), _of: PhantomData }
    }
}

impl<T: Copy> New for Handle<T> {
    #[inline(always)]
    unsafe fn new() -> Self { Handle::<T>::new() }
}

impl<S: Copy, T: Copy> api::New<Handle<S>, S> for Handle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<S>) -> Self { Handle::<T>::from_handle::<S>(handle) }
}

impl<T: Copy> Deref<Tagged<T>> for Handle<T> {
    #[inline(always)]
    unsafe fn deref(this: Self) -> Tagged<T> { Handle::<T>::deref(this) }
}

rt::forward!(Handle<HeapObject> as Deref<TaggedHeapObject>: deref(this: Self) -> TaggedHeapObject = Self::deref_heap_object);
rt::forward!(Handle<Object> as Deref<TaggedObject>: deref(this: Self) -> TaggedObject = Self::deref_object);

impl<T: Copy> Deref<TaggedUnion<T, TaggedObject>> for Handle<T> {
    #[inline(always)]
    unsafe fn deref(this: Self) -> TaggedUnion<T, TaggedObject> { Handle::<T>::deref_2(this) }
}

impl<T: Copy> PatchValue<Tagged<T>> for Handle<T> {
    #[inline(always)]
    unsafe fn patch_value(this: *mut Self, new_value: Tagged<T>) { Handle::<T>::patch_value(this, new_value) }
}

rt::forward!(Handle<Object> as PatchValue<TaggedObject>: patch_value(this: *mut Self, new_value: TaggedObject) = Self::patch_value_object);

impl<T: Copy> Call<Handle<T>, Handle<T>> for HandleEqualTo<T> {
    #[inline(always)]
    unsafe fn call(this: Self, lhs: Handle<T>, rhs: Handle<T>) -> bool { HandleEqualTo::<T>::call(this, lhs, rhs) }
}

impl<T: Copy> hashing::Call<Handle<T>, ()> for HandleHash<T> {
    #[inline(always)]
    unsafe fn call(this: Self, handle: Handle<T>) -> usize { HandleHash::<T>::call(this, handle) }
}

/// ----------------------------------------------------------------------------
/// A stack-allocated class that governs a number of local handles.
/// After a handle scope has been created, all local handles will be
/// allocated within that handle scope until either the handle scope is
/// deleted or another handle scope is created.  If there is already a
/// handle scope and a new one is created, all allocations will take
/// place in the new handle scope until it is deleted.  After that,
/// new handles will again be allocated in the original handle scope.
///
/// After the handle scope of a local handle has been deleted the
/// garbage collector will no longer track the object stored in the
/// handle and may deallocate it.  The behavior of accessing a handle
/// for which the handle scope has been deleted is undefined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleScope {
    pub isolate: *mut Isolate,
    pub prev_next: *mut usize,
    pub prev_limit: *mut usize,
}

impl HandleScope {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    /// Limit for number of handles with --check-handle-count. This is
    /// large enough to compile natives and pass unit tests with some
    /// slack for future changes to natives.
    pub const CHECK_HANDLE_THRESHOLD: i32 = 48 * 1024;
}

impl rt::Destroy for HandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HandleScope) { HandleScope::destroy(this) }
}

/// ----------------------------------------------------------------------------
/// When conservative stack scanning is disabled, DirectHandle is a wrapper
/// around IndirectHandle (i.e. Handle). To preserve conservative stack scanning
/// semantics, DirectHandle be implicitly created from an IndirectHandle, but
/// does not implicitly convert to an IndirectHandle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle<T> {
    pub handle: Handle<T>,
    pub _of: PhantomData<T>,
}

pub type DirectHandleModule = DirectHandle<
    InState3<
        Module,
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluated as i32 },
        { ModuleStatus::EvaluatedError as i32 },
    >,
>;

pub type DirectHandleSourceTextModuleEvaluatingAsync = DirectHandle<
    InState3<
        SourceTextModule,
        { ModuleStatus::EvaluatingAsync as i32 },
        { ModuleStatus::Evaluating as i32 },
        { ModuleStatus::Evaluated as i32 },
    >,
>;

pub type DirectHandleSourceTextModulePreLinking = DirectHandle<
    InState_2<
        SourceTextModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

pub type DirectHandleSyntheticModule = DirectHandle<
    InState_2<
        SyntheticModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

pub type DirectHandleSmi = DirectHandle<Union4<Smi, Undefined, HeapNumber, BigInt>>;

impl<T: Copy> DirectHandle<T> {
    #[inline(always)]
    pub unsafe fn null() -> Self { Self::from_handle(Handle::<T>::null()) }

    #[inline(always)]
    pub unsafe fn make(object: Tagged<T>, isolate: *mut Isolate) -> Self {
        Self::from_handle(Handle::make(object, isolate))
    }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle: Handle::new(), _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn with_object(object: Tagged<T>, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::with_object(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_tagged_2(object: TaggedUnion<T>, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::with_object_tagged_2(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_tagged(object: TaggedUnion<T, TaggedObject>, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::with_object_tagged(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate<U: Copy>(object: U, isolate: *mut LocalIsolate) -> Self
    where
        Handle<T>: compiler::New<U, *mut LocalIsolate>,
    {
        Self { handle: <Handle<T> as compiler::New<U, *mut LocalIsolate>>::new(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_and_local_heap<U: Copy>(object: U, local_heap: *mut LocalHeap) -> Self
    where
        Handle<T>: compiler::New<U, *mut LocalHeap>,
    {
        Self { handle: <Handle<T> as compiler::New<U, *mut LocalHeap>>::new(object, local_heap), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_bigint(handle: DirectHandle<BigInt>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_native_context(handle: DirectHandle<NativeContext>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_name_dictionary(handle: DirectHandle<NameDictionary>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_number_dictionary(handle: DirectHandle<NumberDictionary>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_fixed_array(handle: DirectHandle<FixedArray>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_code(handle: DirectHandle<Code>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_interceptor_info(handle: DirectHandle<InterceptorInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_function(handle: DirectHandle<JSFunction>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_global_proxy(handle: DirectHandle<JSGlobalProxy>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_object(handle: DirectHandle<JSObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_receiver(handle: DirectHandle<JSReceiver>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_map(handle: DirectHandle<Map>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_name(handle: DirectHandle<Name>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_undefined_read_only(handle: DirectHandle<ReadOnly<Undefined>>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle(handle: DirectHandle<String>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_swiss_name_dictionary(handle: DirectHandle<SwissNameDictionary>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_prototype(handle: DirectHandle<JSPrototype>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_array(handle: DirectHandle<WasmArray>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_custom_map(handle: DirectHandle<WasmCustomMap>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_exported_function(handle: DirectHandle<WasmExportedFunction>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_bound_function(handle: DirectHandle<JSBoundFunction>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array(handle: DirectHandle<JSArray>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array_buffer_view(handle: DirectHandle<JSArrayBufferView>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_date_time_format(handle: DirectHandle<JSDateTimeFormat>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_global_object(handle: DirectHandle<JSGlobalObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_module_namespace(handle: DirectHandle<JSModuleNamespace>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_number_format(handle: DirectHandle<JSNumberFormat>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_primitive_wrapper(handle: DirectHandle<JSPrimitiveWrapper>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_typed_array(handle: DirectHandle<JSTypedArray>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_exception_package(handle: DirectHandle<WasmExceptionPackage>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_tag_object(handle: DirectHandle<WasmTagObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array_buffer(handle: DirectHandle<JSArrayBuffer>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_map(handle: DirectHandle<JSMap>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_promise(handle: DirectHandle<JSPromise>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_proxy(handle: DirectHandle<JSProxy>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_regexp(handle: DirectHandle<JSRegExp>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_set(handle: DirectHandle<JSSet>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_instant(handle: DirectHandle<JSTemporalInstant>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_date(handle: DirectHandle<JSTemporalPlainDate>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_month_day(
        handle: DirectHandle<JSTemporalPlainMonthDay>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_time(handle: DirectHandle<JSTemporalPlainTime>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_year_month(
        handle: DirectHandle<JSTemporalPlainYearMonth>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_callable(handle: DirectHandle<JSCallable>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_instance_object(handle: DirectHandle<WasmInstanceObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_memory_object(handle: DirectHandle<WasmMemoryObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_direct_handle(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_internalized_string(handle: DirectHandle<InternalizedString>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_symbol(handle: DirectHandle<Symbol>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_function_template_info(handle: DirectHandle<FunctionTemplateInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_finalization_registry(handle: DirectHandle<JSFinalizationRegistry>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_null(handle: DirectHandle<Null>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_script(handle: DirectHandle<Script>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_shared_function_info(handle: DirectHandle<SharedFunctionInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi(handle: DirectHandle<Smi>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_undefined(handle: DirectHandle<Undefined>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_any(handle: DirectHandle<JSAny>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_one_byte_string(handle: DirectHandle<SeqOneByteString>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_two_byte_string(handle: DirectHandle<SeqTwoByteString>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_object_template_info(handle: DirectHandle<ObjectTemplateInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle(handle: Handle<T>) -> Self { Self { handle, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_handle_read_only(handle: Handle<ReadOnly<T>>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_true(handle: Handle<True>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_number_dictionary(handle: Handle<NumberDictionary>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_byte_array(handle: Handle<ByteArray>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_fixed_array(handle: Handle<FixedArray>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_internalized_string(handle: Handle<InternalizedString>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_name_dictionary(handle: Handle<NameDictionary>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_null(handle: Handle<Null>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_string(handle: Handle<String>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_the_hole(handle: Handle<TheHole>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_undefined(handle: Handle<Undefined>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_wasm_null(handle: Handle<WasmNull>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_array(handle: Handle<JSArray>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_function(handle: Handle<JSFunction>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_global_object(handle: Handle<JSGlobalObject>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_object(handle: Handle<JSObject>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_proxy(handle: Handle<JSProxy>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_typed_array(handle: Handle<JSTypedArray>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_module(handle: Handle<InState<Module, { ModuleStatus::Evaluated as i32 }>>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_module_2(
        handle: Handle<InState<Module, { ModuleStatus::EvaluatedError as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_module_3(handle: Handle<InState<Module, { ModuleStatus::Linked as i32 }>>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_module_5(handle: Handle<InState<Module, { ModuleStatus::Linking as i32 }>>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_module_6(handle: Handle<InState<Module, { ModuleStatus::PreLinking as i32 }>>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_handle_3(
        handle: Handle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_handle(
        handle: Handle<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_handle_2(
        handle: Handle<InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_symbol(handle: Handle<Symbol>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_bigint(handle: Handle<BigInt>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_code(handle: Handle<Code>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_foreign(handle: Handle<Foreign>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_heap_number(handle: Handle<HeapNumber>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_array_buffer(handle: Handle<JSArrayBuffer>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_receiver(handle: Handle<JSReceiver>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_property_cell(handle: Handle<PropertyCell>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_script(handle: Handle<Script>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi(handle: Handle<Smi>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_any(handle: Handle<JSAny>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_number(handle: Handle<Number>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_undefined_union(handle: Handle<Union<Undefined, FixedArray>>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_slot(slot: *mut usize) -> Self { Self::from_handle(Handle::<T>::with_location(slot)) }

    #[inline(always)]
    pub unsafe fn arrow(self) -> Handle<T> { self.handle }

    #[inline(always)]
    pub unsafe fn deref(self) -> Tagged<T> { self.handle.deref() }

    #[inline(always)]
    pub unsafe fn deref_3(self) -> TaggedUnion<T> { self.handle.deref_3() }

    #[inline(always)]
    pub unsafe fn deref_2(self) -> TaggedUnion<T, TaggedObject> { self.handle.deref_2() }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle.base.is_null() }

    /// Sets this Handle's value, in place, with a new value. Notice that, for
    /// efficiency reasons, this is implemented by calling method PatchValue of the
    /// underlying indirect handle. However, it should be considered as equivalent
    /// to a simple handle assignment, i.e., as if affecting only the specific
    /// handle and not all other indirect handles with the same location.
    /// TODO(42203211): Calls to this method will eventually be replaced by direct
    /// handle assignments, when the migration to direct handles is complete.
    #[inline(always)]
    pub unsafe fn set_value<U: Copy>(this: *mut Self, new_value: U)
    where
        Handle<T>: PatchValue<U>,
    {
        <Handle<T> as PatchValue<U>>::patch_value(&raw mut (*this).handle, new_value);
    }

    #[inline(always)]
    pub unsafe fn is_identical_to<S: Copy>(self, other: Handle<S>) -> bool {
        self.handle.base.is_identical_to_handle_base(other.base)
    }

    #[inline(always)]
    pub unsafe fn is_identical_to_direct_handle<S: Copy>(self, other: DirectHandle<S>) -> bool {
        self.handle.base.is_identical_to_handle_base(other.handle.base)
    }

    #[inline]
    pub unsafe fn with_do_not_check(do_not_check: no_checking_tag) -> Self {
        _ = StackAllocated::new(do_not_check);
        Self { handle: Handle::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_other(other: Self, do_not_check: no_checking_tag) -> Self {
        _ = StackAllocated::new(do_not_check);
        Self { handle: other.handle, _of: PhantomData }
    }
}

impl DirectHandle<FieldType> {
    #[inline(always)]
    pub unsafe fn with_object_field_type(object: Tagged<FieldType, TaggedObject>, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<FieldType>::with_object_field_type(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_field_type(self) -> Tagged<FieldType, TaggedObject> { self.handle.deref_field_type() }
}

impl DirectHandle<HeapObject> {
    #[inline(always)]
    pub unsafe fn with_object_heap_object(object: TaggedHeapObject, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<HeapObject>::with_object_heap_object(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_trusted_byte_array(handle: DirectHandle<TrustedByteArray>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_receiver_union(handle: DirectHandle<Union<JSReceiver, Undefined>>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_exception_tag(handle: DirectHandle<WasmExceptionTag>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_struct(handle: DirectHandle<WasmStruct>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_ordered_name_dictionary(handle: Handle<OrderedNameDictionary>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_small_ordered_name_dictionary(handle: Handle<SmallOrderedNameDictionary>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_wasm_struct(handle: Handle<WasmStruct>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_heap_object(self) -> TaggedHeapObject { self.handle.deref_heap_object() }
}

impl DirectHandle<Object> {
    #[inline(always)]
    pub unsafe fn with_object_object(object: TaggedObject, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<Object>::with_object_object(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_accessor_info(handle: DirectHandle<AccessorInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_accessor_pair(handle: DirectHandle<AccessorPair>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_aliased_arguments_entry(handle: DirectHandle<AliasedArgumentsEntry>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_array_boilerplate_description(
        handle: DirectHandle<ArrayBoilerplateDescription>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_array_list(handle: DirectHandle<ArrayList>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_break_point_info(handle: DirectHandle<BreakPointInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_bytecode_wrapper(handle: DirectHandle<BytecodeWrapper>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_call_site_info(handle: DirectHandle<CallSiteInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_cell(handle: DirectHandle<Cell>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_class_positions(handle: DirectHandle<ClassPositions>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_context(handle: DirectHandle<Context>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_code_cache_for_testing(
        handle: DirectHandle<CppGCManaged<CodeCacheForTesting>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_debug_script_scope_info(handle: DirectHandle<DebugScriptScopeInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_ephemeron_hash_table(handle: DirectHandle<EphemeronHashTable>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_error_stack_data(handle: DirectHandle<ErrorStackData>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_feedback_vector(handle: DirectHandle<FeedbackVector>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_field_type(handle: DirectHandle<FieldType>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_heap_object(handle: DirectHandle<HeapObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_async_function_object(handle: DirectHandle<JSAsyncFunctionObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_generator_object(handle: DirectHandle<JSGeneratorObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_message_object(handle: DirectHandle<JSMessageObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_segment_data_object(handle: DirectHandle<JSSegmentDataObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_futex_managed_object_wait_list(
        handle: DirectHandle<Managed<FutexManagedObjectWaitList>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_mega_dom_handler(handle: DirectHandle<MegaDomHandler>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_object_boilerplate_description(
        handle: DirectHandle<ObjectBoilerplateDescription>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_on_heap_basic_block_profiler_data(
        handle: DirectHandle<OnHeapBasicBlockProfilerData>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_primitive_heap_object(handle: DirectHandle<PrimitiveHeapObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_property_cell(handle: DirectHandle<PropertyCell>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_null_read_only(handle: DirectHandle<ReadOnly<Null>>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_regexp_data_wrapper(handle: DirectHandle<RegExpDataWrapper>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_scope_info(handle: DirectHandle<ScopeInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module(handle: DirectHandle<SourceTextModule>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_info_entry(
        handle: DirectHandle<SourceTextModuleInfoEntry>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_stack_frame_info(handle: DirectHandle<StackFrameInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_string_set(handle: DirectHandle<StringSet>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_template_info(handle: DirectHandle<TemplateInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_tuple2(handle: DirectHandle<Tuple2>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi_union(handle: DirectHandle<Union<Smi, Foreign>>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi_union_2(handle: DirectHandle<UnionStringFunctionTemplateInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi_union_3(handle: DirectHandle<UnionStringSourceTextModule>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_numeric(handle: DirectHandle<Numeric>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_number(handle: DirectHandle<Number>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi_union_4(handle: DirectHandle<Union<Smi, PromiseReaction>>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_string(handle: DirectHandle<Union<String, Undefined>>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_symbol_union(handle: DirectHandle<Union3<Symbol, JSReceiver, Undefined>>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_custom_map_wrapper(handle: DirectHandle<WasmCustomMapWrapper>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_func_ref(handle: DirectHandle<WasmFuncRef>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_module_object(handle: DirectHandle<WasmModuleObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_value_object(handle: DirectHandle<WasmValueObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_weak_array_list(handle: DirectHandle<WeakArrayList>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_weak_cell(handle: DirectHandle<WeakCell>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_weak_fixed_array(handle: DirectHandle<WeakFixedArray>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_accessor_info(handle: Handle<AccessorInfo>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_arguments_marker(handle: Handle<ArgumentsMarker>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_boolean(handle: Handle<Boolean>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_cell(handle: Handle<Cell>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_false(handle: Handle<False>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_heap_object(handle: Handle<HeapObject>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_instruction_stream(handle: Handle<InstructionStream>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_date(handle: Handle<JSDate>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_global_proxy(handle: Handle<JSGlobalProxy>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_promise(handle: Handle<JSPromise>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_name(handle: Handle<Name>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_property_cell_hole(handle: Handle<PropertyCellHole>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_shared_function_info(handle: Handle<SharedFunctionInfo>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_tdz_hole(handle: Handle<TdzHole>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_termination_exception(handle: Handle<TerminationException>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_uninitialized_heap_number(handle: Handle<UninitializedHeapNumber>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_uninitialized_hole(handle: Handle<UninitializedHole>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union(handle: Handle<Union<Smi, Cell>>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_2(handle: Handle<UnionStringFunctionTemplateInfo>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_4(
        handle: Handle<Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_object(self) -> TaggedObject { self.handle.deref_object() }

    #[inline(always)]
    pub unsafe fn address(self) -> usize { self.handle.base.address() }
}

impl DirectHandle<ReadOnly<Null>> {
    #[inline(always)]
    pub unsafe fn with_object_null(
        object: TaggedReadOnly<ReadOnly<Null>, Tagged<Null>>,
        isolate: *mut Isolate,
    ) -> Self {
        Self { handle: Handle::with_object_read_only(object, isolate), _of: PhantomData }
    }
}

impl DirectHandle<ReadOnly<Undefined>> {
    #[inline(always)]
    pub unsafe fn with_object_undefined(
        object: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
        isolate: *mut Isolate,
    ) -> Self {
        Self { handle: Handle::with_object_read_only(object, isolate), _of: PhantomData }
    }
}

impl DirectHandle<Smi> {
    #[inline(always)]
    pub unsafe fn with_object_smi(object: TaggedSmi, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<Smi>::with_object_smi(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_smi(self) -> TaggedSmi { self.handle.deref_smi() }
}

impl DirectHandle<FixedArray> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_global_dictionary(handle: DirectHandle<GlobalDictionary>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_simple_name_dictionary(handle: DirectHandle<SimpleNameDictionary>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_simple_number_dictionary(handle: DirectHandle<SimpleNumberDictionary>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<JSArray> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_regexp_result_indices(handle: DirectHandle<JSRegExpResultIndices>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_template_literal_object(handle: Handle<TemplateLiteralObject>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<JSDisposableStackBase> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_async_disposable_stack(handle: DirectHandle<JSAsyncDisposableStack>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_sync_disposable_stack(handle: DirectHandle<JSSyncDisposableStack>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_async_disposable_stack(handle: Handle<JSAsyncDisposableStack>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_sync_disposable_stack(handle: Handle<JSSyncDisposableStack>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<JSFunctionOrBoundFunctionOrWrappedFunction> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_wrapped_function(handle: DirectHandle<JSWrappedFunction>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<JSModuleNamespace> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_deferred_module_namespace(
        handle: DirectHandle<JSDeferredModuleNamespace>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<JSReceiver> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array_iterator(handle: DirectHandle<JSArrayIterator>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_data_view_or_rab_gsab_data_view(
        handle: DirectHandle<JSDataViewOrRabGsabDataView>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_date(handle: DirectHandle<JSDate>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_raw_json(handle: DirectHandle<JSRawJson>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_duration(handle: DirectHandle<JSTemporalDuration>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_date_time(
        handle: DirectHandle<JSTemporalPlainDateTime>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_zoned_date_time(
        handle: DirectHandle<JSTemporalZonedDateTime>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_object_union(handle: DirectHandle<Union<JSObject, JSProxy>>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_regexp(handle: Handle<JSRegExp>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<Map> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_interceptor_map(handle: DirectHandle<JSInterceptorMap>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl<const N: i32, const M: i32> DirectHandle<InState2<SourceTextModule, N, M>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_direct_handle_2(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl
    DirectHandle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >
{
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_in_state_evaluating_async(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<InState2<SourceTextModule, { ModuleStatus::Linked as i32 }, { ModuleStatus::Evaluating as i32 }>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_in_state_linked(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::Linked as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<Module> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_module(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_synthetic_module(
        handle: DirectHandle<InState<SyntheticModule, { ModuleStatus::Evaluating as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_synthetic_module(handle: Handle<SyntheticModule>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<RegExpData> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_atom_regexp_data(handle: DirectHandle<AtomRegExpData>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_ir_regexp_data(handle: DirectHandle<IrRegExpData>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<SourceTextModule> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_source_text_module(
        handle: Handle<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<String> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_string(handle: DirectHandle<SeqString>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_seq_one_byte_string(handle: Handle<SeqOneByteString>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_seq_two_byte_string(handle: Handle<SeqTwoByteString>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<TemplateInfo> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_dictionary_template_info(handle: DirectHandle<DictionaryTemplateInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<TrustedObject> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_import_data(handle: DirectHandle<WasmImportData>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_trusted_instance_data(handle: DirectHandle<WasmTrustedInstanceData>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<UncompiledData> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_with_preparse_data(
        handle: DirectHandle<UncompiledDataWithPreparseData>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_with_preparse_data_and_job(
        handle: DirectHandle<UncompiledDataWithPreparseDataAndJob>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_without_preparse_data(
        handle: DirectHandle<UncompiledDataWithoutPreparseData>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_without_preparse_data_with_job(
        handle: DirectHandle<UncompiledDataWithoutPreparseDataWithJob>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<Union<ByteArray, FixedArray>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_byte_array(handle: DirectHandle<ByteArray>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<Union3<Code, BytecodeArray, Undefined>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_bytecode_array(handle: DirectHandle<BytecodeArray>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_bytecode_array(handle: Handle<BytecodeArray>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_code_union(handle: Handle<Union<Code, BytecodeArray>>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<JSAny> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_function_or_bound_function_or_wrapped_function(
        handle: DirectHandle<JSFunctionOrBoundFunctionOrWrappedFunction>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_undefined_union(handle: DirectHandle<Union<Undefined, String>>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_global_object(handle: DirectHandle<WasmGlobalObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<Union<Undefined, AccessCheckInfo>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_access_check_info(handle: DirectHandle<AccessCheckInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<UnionJSFunction> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_bound_function_union(
        handle: DirectHandle<UnionJSProxyJSGeneratorObject>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<Context> {
    #[inline(always)]
    pub unsafe fn from_handle_native_context(handle: Handle<NativeContext>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<JSObject> {
    #[inline(always)]
    pub unsafe fn from_handle_js_collator(handle: Handle<JSCollator>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_jsv8_break_iterator(handle: Handle<JSV8BreakIterator>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<JSWeakCollection> {
    #[inline(always)]
    pub unsafe fn from_handle_js_weak_map(handle: Handle<JSWeakMap>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl<const N: i32> DirectHandle<InStateLinked<N>> {
    #[inline(always)]
    pub unsafe fn from_handle_module_4(
        handle: Handle<InState<Module, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<InState2<SourceTextModule, { ModuleStatus::Linked as i32 }, { ModuleStatus::Evaluated as i32 }>> {
    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_in_state_linked(
        handle: Handle<InState<SourceTextModule, { ModuleStatus::Linked as i32 }>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandleSourceTextModulePreLinking {
    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_in_state_pre_linking(
        handle: Handle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>,
    ) -> Self {
        Self { handle: HandlePreLinkingSourceTextModule::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_in_state_pre_linking_2(
        handle: Handle<
            InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
        >,
    ) -> Self {
        Self { handle: HandlePreLinkingSourceTextModule::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<UnionStringFunctionTemplateInfo> {
    #[inline(always)]
    pub unsafe fn from_handle_function_template_info(handle: Handle<FunctionTemplateInfo>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl<T: Copy> New for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new() -> Self { DirectHandle::<T>::new() }
}

impl<T: Copy> compiler::New<Tagged<T>, *mut Isolate> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, isolate: *mut Isolate) -> Self { DirectHandle::<T>::with_object(object, isolate) }
}

rt::forward!(DirectHandle<FieldType> as compiler::New<Tagged<FieldType, TaggedObject>, *mut Isolate>: new(object: Tagged<FieldType, TaggedObject>, isolate: *mut Isolate) -> Self = Self::with_object_field_type);
rt::forward!(DirectHandle<HeapObject> as compiler::New<TaggedHeapObject, *mut Isolate>: new(object: TaggedHeapObject, isolate: *mut Isolate) -> Self = Self::with_object_heap_object);
rt::forward!(DirectHandle<Object> as compiler::New<TaggedObject, *mut Isolate>: new(object: TaggedObject, isolate: *mut Isolate) -> Self = Self::with_object_object);
#[cfg(feature = "unittests")]
rt::forward!(DirectHandle<ReadOnly<FixedArray>> as compiler::New<TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>, *mut Isolate>: new(object: TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>, isolate: *mut Isolate) -> Self = Self::with_object_fixed_array);
#[cfg(feature = "unittests")]
rt::forward!(DirectHandle<ReadOnly<InternalizedString>> as compiler::New<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>, *mut Isolate>: new(object: TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>, isolate: *mut Isolate) -> Self = Self::with_object_internalized_string);
rt::forward!(DirectHandle<ReadOnly<Null>> as compiler::New<TaggedReadOnly<ReadOnly<Null>, Tagged<Null>>, *mut Isolate>: new(object: TaggedReadOnly<ReadOnly<Null>, Tagged<Null>>, isolate: *mut Isolate) -> Self = Self::with_object_null);
rt::forward!(DirectHandle<ReadOnly<Undefined>> as compiler::New<TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>, *mut Isolate>: new(object: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>, isolate: *mut Isolate) -> Self = Self::with_object_undefined);
rt::forward!(DirectHandle<Smi> as compiler::New<TaggedSmi, *mut Isolate>: new(object: TaggedSmi, isolate: *mut Isolate) -> Self = Self::with_object_smi);

impl<T: Copy> compiler::New<TaggedUnion<T>, *mut Isolate> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T>, isolate: *mut Isolate) -> Self {
        DirectHandle::<T>::with_object_tagged_2(object, isolate)
    }
}

impl<T: Copy> compiler::New<TaggedUnion<T, TaggedObject>, *mut Isolate> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T, TaggedObject>, isolate: *mut Isolate) -> Self {
        DirectHandle::<T>::with_object_tagged(object, isolate)
    }
}

impl<U: Copy, T: Copy> compiler::New<U, *mut LocalIsolate> for DirectHandle<T>
where
    Handle<T>: compiler::New<U, *mut LocalIsolate>,
{
    #[inline(always)]
    unsafe fn new(object: U, isolate: *mut LocalIsolate) -> Self {
        DirectHandle::<T>::with_object_local_isolate::<U>(object, isolate)
    }
}

impl<U: Copy, T: Copy> compiler::New<U, *mut LocalHeap> for DirectHandle<T>
where
    Handle<T>: compiler::New<U, *mut LocalHeap>,
{
    #[inline(always)]
    unsafe fn new(object: U, local_heap: *mut LocalHeap) -> Self {
        DirectHandle::<T>::with_object_and_local_heap::<U>(object, local_heap)
    }
}

impl<T: Copy> api::New<DirectHandle<BigInt>, BigInt> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<BigInt>) -> Self { DirectHandle::<T>::from_direct_handle_bigint(handle) }
}

rt::forward!(DirectHandle<FixedArray> as api::New<DirectHandle<GlobalDictionary>, GlobalDictionary>: new(handle: DirectHandle<GlobalDictionary>) -> Self = Self::from_direct_handle_global_dictionary);

impl<T: Copy> api::New<DirectHandle<NameDictionary>, NameDictionary> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<NameDictionary>) -> Self {
        DirectHandle::<T>::from_direct_handle_name_dictionary(handle)
    }
}

impl<T: Copy> api::New<DirectHandle<NumberDictionary>, NumberDictionary> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<NumberDictionary>) -> Self {
        DirectHandle::<T>::from_direct_handle_number_dictionary(handle)
    }
}

rt::forward!(DirectHandle<FixedArray> as api::New<DirectHandle<SimpleNameDictionary>, SimpleNameDictionary>: new(handle: DirectHandle<SimpleNameDictionary>) -> Self = Self::from_direct_handle_simple_name_dictionary);
rt::forward!(DirectHandle<FixedArray> as api::New<DirectHandle<SimpleNumberDictionary>, SimpleNumberDictionary>: new(handle: DirectHandle<SimpleNumberDictionary>) -> Self = Self::from_direct_handle_simple_number_dictionary);

impl<T: Copy> api::New<DirectHandle<JSFunction>, JSFunction> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSFunction>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_function(handle)
    }
}

impl<T: Copy> api::New<DirectHandle<JSObject>, JSObject> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSObject>) -> Self { DirectHandle::<T>::from_direct_handle_js_object(handle) }
}

impl<T: Copy> api::New<DirectHandle<JSReceiver>, JSReceiver> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSReceiver>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_receiver(handle)
    }
}

impl<T: Copy> api::New<DirectHandle<Name>, Name> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Name>) -> Self { DirectHandle::<T>::from_direct_handle_name(handle) }
}

impl<T: Copy> api::New<DirectHandle<String>, String> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<String>) -> Self { DirectHandle::<T>::from_direct_handle(handle) }
}

impl<T: Copy> api::New<DirectHandle<SwissNameDictionary>, SwissNameDictionary> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<SwissNameDictionary>) -> Self {
        DirectHandle::<T>::from_direct_handle_swiss_name_dictionary(handle)
    }
}

impl<T: Copy> api::New<DirectHandle<JSPrototype>, JSPrototype> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSPrototype>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_prototype(handle)
    }
}

impl<T: Copy> builtins_intl::New<JSDateTimeFormat> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSDateTimeFormat>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_date_time_format(handle)
    }
}

impl<T: Copy> api::New<DirectHandle<JSModuleNamespace>, JSModuleNamespace> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSModuleNamespace>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_module_namespace(handle)
    }
}

impl<T: Copy> builtins_intl::New<JSNumberFormat> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSNumberFormat>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_number_format(handle)
    }
}

impl<T: Copy> api::New<DirectHandle<JSArrayBuffer>, JSArrayBuffer> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSArrayBuffer>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_array_buffer(handle)
    }
}

impl<T: Copy> api::New<DirectHandle<JSPromise>, JSPromise> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSPromise>) -> Self { DirectHandle::<T>::from_direct_handle_js_promise(handle) }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> bytecode_generator::New for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<InternalizedString>) -> Self {
        DirectHandle::<T>::from_direct_handle_internalized_string(handle)
    }
}

impl<T: Copy> api::New<DirectHandle<Symbol>, Symbol> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Symbol>) -> Self { DirectHandle::<T>::from_direct_handle_symbol(handle) }
}

#[cfg(feature = "unittests")]
rt::forward!(DirectHandle<Object> as api::New<DirectHandle<Boolean>, Boolean>: new(handle: DirectHandle<Boolean>) -> Self = Self::from_direct_handle_boolean);
#[cfg(feature = "unittests")]
rt::forward!(DirectHandle<Object> as api::New<DirectHandle<HeapNumber>, HeapNumber>: new(handle: DirectHandle<HeapNumber>) -> Self = Self::from_direct_handle_heap_number);

impl<T: Copy> api::New<DirectHandle<Null>, Null> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Null>) -> Self { DirectHandle::<T>::from_direct_handle_null(handle) }
}

impl<T: Copy> api::New<DirectHandle<Smi>, Smi> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Smi>) -> Self { DirectHandle::<T>::from_direct_handle_smi(handle) }
}

impl<T: Copy> api::New<DirectHandle<Undefined>, Undefined> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Undefined>) -> Self { DirectHandle::<T>::from_direct_handle_undefined(handle) }
}

rt::forward!(DirectHandle<Object> as api::New<DirectHandle<UnionStringFunctionTemplateInfo>, UnionStringFunctionTemplateInfo>: new(handle: DirectHandle<UnionStringFunctionTemplateInfo>) -> Self = Self::from_direct_handle_smi_union_2);

impl<T: Copy> api::New<DirectHandle<JSAny>, JSAny> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSAny>) -> Self { DirectHandle::<T>::from_direct_handle_js_any(handle) }
}

rt::forward!(DirectHandle<Object> as api::New<DirectHandle<Number>, Number>: new(handle: DirectHandle<Number>) -> Self = Self::from_direct_handle_number);

impl<T: Copy> api::New<DirectHandle<SeqOneByteString>, SeqOneByteString> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<SeqOneByteString>) -> Self {
        DirectHandle::<T>::from_direct_handle_seq_one_byte_string(handle)
    }
}

impl<T: Copy> api::New<DirectHandle<SeqTwoByteString>, SeqTwoByteString> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<SeqTwoByteString>) -> Self {
        DirectHandle::<T>::from_direct_handle_seq_two_byte_string(handle)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DirectHandle<String> as api::New<DirectHandle<ConsString>, ConsString>: new(handle: DirectHandle<ConsString>) -> Self = Self::from_direct_handle_cons_string);
#[cfg(feature = "unittests")]
rt::forward!(DirectHandle<String> as api::New<DirectHandle<ExternalString>, ExternalString>: new(handle: DirectHandle<ExternalString>) -> Self = Self::from_direct_handle_external_string);

impl<T: Copy> api::New<Handle<T>, T> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<T>) -> Self { DirectHandle::<T>::from_handle(handle) }
}

impl<T: Copy> Deref<Tagged<T>> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn deref(this: Self) -> Tagged<T> { DirectHandle::<T>::deref(this) }
}

rt::forward!(DirectHandle<HeapObject> as Deref<TaggedHeapObject>: deref(this: Self) -> TaggedHeapObject = Self::deref_heap_object);
rt::forward!(DirectHandle<Object> as Deref<TaggedObject>: deref(this: Self) -> TaggedObject = Self::deref_object);

impl<T: Copy> Deref<TaggedUnion<T>> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn deref(this: Self) -> TaggedUnion<T> { DirectHandle::<T>::deref_3(this) }
}

impl<T: Copy> Deref<TaggedUnion<T, TaggedObject>> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn deref(this: Self) -> TaggedUnion<T, TaggedObject> { DirectHandle::<T>::deref_2(this) }
}

pub trait PatchValue<T>: Sized {
    unsafe fn patch_value(this: *mut Self, new_value: T);
}

#[inline(always)]
pub unsafe fn indirect_handle<T: Copy>(handle: DirectHandle<T>) -> Handle<T> { handle.handle }

#[inline(always)]
pub unsafe fn indirect_handle_with_isolate<T: Copy>(handle: DirectHandle<T>, isolate: *mut Isolate) -> Handle<T> {
    handle.handle
}

impl<T: Copy> IndirectHandle<Isolate, T> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn indirect_handle(handle: Self, isolate: *mut Isolate) -> Handle<T> {
        indirect_handle_with_isolate::<T>(handle, isolate)
    }
}

#[inline(always)]
pub unsafe fn indirect_handle_with_isolate_local_isolate<T: Copy>(
    handle: DirectHandle<T>,
    isolate: *mut LocalIsolate,
) -> Handle<T> {
    handle.handle
}

impl<T: Copy> IndirectHandle<LocalIsolate, T> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn indirect_handle(handle: Self, isolate: *mut LocalIsolate) -> Handle<T> {
        indirect_handle_with_isolate_local_isolate::<T>(handle, isolate)
    }
}

/// A variant of DirectHandle that is suitable for off-stack allocation.
/// Used internally by DirectHandleVector<T>. Not to be used directly!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleUnchecked<T> {
    pub base: DirectHandle<T>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> DirectHandleUnchecked<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: DirectHandle::with_do_not_check(StackAllocated::DO_NOT_CHECK), _of: PhantomData }
    }

    /// Implicit conversion from handles.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn from_direct_handle(other: DirectHandle<T>) -> Self {
        Self { base: DirectHandle::with_other(other, StackAllocated::DO_NOT_CHECK), _of: PhantomData }
    }
}

impl<T: Copy> New for DirectHandleUnchecked<T> {
    #[inline(always)]
    unsafe fn new() -> Self { DirectHandleUnchecked::<T>::new() }
}

impl<T: Copy> small_vector::New<DirectHandle<T>> for DirectHandleUnchecked<T> {
    #[inline(always)]
    unsafe fn new(other: DirectHandle<T>) -> Self { DirectHandleUnchecked::<T>::from_direct_handle(other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVector<T> {
    pub backing: vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> DirectHandleVector<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::destroy(&raw mut (*this).backing); }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        VectorConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
    {
        Self { backing: vector::new_copy(&raw const (*other).backing), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { backing: vector::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn from_local_isolate(isolate: *mut LocalIsolate) -> Self {
        Self { backing: vector::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_isolate(isolate: *mut Isolate, n: usize) -> Self
    where
        VectorConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
    {
        Self { backing: vector::with_n(n), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>> {
        WrappedIterator::new(vector::begin_mut(&raw mut (*this).backing))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>> {
        WrappedIterator::new(vector::end_mut(&raw mut (*this).backing))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector::size(&raw const (*this).backing) }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize)
    where
        __split_buffer<DirectHandleUnchecked<T>>: rt::Destroy,
    {
        vector::reserve(&raw mut (*this).backing, n);
    }

    #[inline]
    pub unsafe fn index_mut(this: *mut Self, n: usize) -> *mut DirectHandle<T> {
        vector::index_mut(&raw mut (*this).backing, n) as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn data_mut(this: *mut Self) -> *mut DirectHandle<T> {
        vector::data_mut(&raw mut (*this).backing) as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const DirectHandle<T> {
        vector::data(&raw const (*this).backing) as *const DirectHandle<T>
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: DirectHandle<T>)
    where
        __split_buffer<DirectHandleUnchecked<T>>: rt::Destroy,
    {
        vector::push_back(&raw mut (*this).backing, DirectHandleUnchecked::from_direct_handle(x));
    }

    #[inline]
    pub unsafe fn emplace_back<U: Copy>(this: *mut Self, args: U, args_2: *mut Isolate)
    where
        __split_buffer<DirectHandleUnchecked<T>>: rt::Destroy,
        DirectHandle<T>: compiler::New<U, *mut Isolate>,
    {
        vector::push_back(
            &raw mut (*this).backing,
            DirectHandleUnchecked::from_direct_handle(<DirectHandle<T> as compiler::New<U, *mut Isolate>>::new(
                args, args_2,
            )),
        );
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, n: usize)
    where
        VectorConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
        SplitBufferConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            __split_buffer<DirectHandleUnchecked<T>>,
        >: rt::Destroy,
        __split_buffer<DirectHandleUnchecked<T>>: rt::Destroy,
    {
        vector::resize(&raw mut (*this).backing, n);
    }
}

impl DirectHandleVector<AccessorPair> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { backing: VectorAccessorPairDirectHandleUnchecked::new_move(&raw mut (*other).backing), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        VectorAccessorPairDirectHandleUnchecked::assign_move(&raw mut (*this).backing, &raw mut (*other).backing);
        this
    }
}

impl<T: Copy> Dtor<(), (), (), 0, 0, 0> for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { DirectHandleVector::<T>::destroy(this) }
}

rt::forward!(DirectHandleVector<AccessorPair> as NewWithZone<*mut DirectHandleVector<AccessorPair>, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(DirectHandleVector<AccessorPair> as OpAssign<*mut DirectHandleVector<AccessorPair>, (), (), ()>: op_assign(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);

impl<T: Copy> NewWithZone<*const DirectHandleVector<T>, (), false, (), (), false> for DirectHandleVector<T>
where
    VectorConstructTransaction<
        DirectHandleUnchecked<T>,
        allocator<DirectHandleUnchecked<T>>,
        vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { DirectHandleVector::<T>::new_copy(other) }
}

impl DirectHandleVector<JSPromise> {
    #[inline]
    pub unsafe fn index(this: *const Self, n: usize) -> *const DirectHandle<JSPromise> {
        VectorJSPromise::index(&raw const (*this).backing, n) as *const DirectHandle<JSPromise>
    }
}

impl DirectHandleVector<InternalizedString> {
    #[inline]
    pub unsafe fn emplace_back_internalized_string(this: *mut Self, args: DirectHandle<InternalizedString>) {
        VectorInternalizedString::push_back(&raw mut (*this).backing, DirectHandleUnchecked::from_direct_handle(args));
    }
}

impl<T: Copy> rt::Destroy for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleVector<T>) { DirectHandleVector::destroy(this) }
}

impl<T: Copy> api::New<*mut Isolate, Isolate> for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate) -> Self { DirectHandleVector::<T>::new(isolate) }
}

impl<T: Copy> api::New<*mut LocalIsolate, LocalIsolate> for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn new(isolate: *mut LocalIsolate) -> Self { DirectHandleVector::<T>::from_local_isolate(isolate) }
}

impl<T: Copy> Size for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { DirectHandleVector::<T>::size(this) }
}

impl<T: Copy> Data<*mut DirectHandleVector<T>, *mut DirectHandle<T>> for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut DirectHandle<T> { DirectHandleVector::<T>::data_mut(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleSmallVector<T, const SIZE: usize> {
    pub backing: SmallVector<DirectHandleUnchecked<T>, SIZE>,
    pub _of: PhantomData<T>,
}

impl<T: Copy, const SIZE: usize> DirectHandleSmallVector<T, SIZE> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SmallVector::destroy(&raw mut (*this).backing); }

    #[inline]
    pub unsafe fn construct<IsolateT: Copy, const N: usize>(this: *mut Self, isolate: *mut IsolateT) {
        (*this).backing = rt::zeroed::<SmallVector<DirectHandleUnchecked<T>, SIZE>>();
        SmallVector::construct::<N>(&raw mut (*this).backing);
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandle<T> {
        SmallVector::data_mut(&raw mut (*this).backing) as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator<*mut DirectHandleUnchecked<T>, DirectHandle<T>> {
        WrappedIterator::new(SmallVector::begin_mut(&raw mut (*this).backing))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator<*mut DirectHandleUnchecked<T>, DirectHandle<T>> {
        WrappedIterator::new(SmallVector::end_mut(&raw mut (*this).backing))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { SmallVector::size(&raw const (*this).backing) }

    #[inline]
    pub unsafe fn index_mut(this: *mut Self, n: usize) -> *mut DirectHandle<T> {
        SmallVector::index_mut(&raw mut (*this).backing, n) as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: DirectHandle<T>) {
        SmallVector::push_back(&raw mut (*this).backing, DirectHandleUnchecked::from_direct_handle(x));
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize) { SmallVector::reserve(&raw mut (*this).backing, n); }
}

pub type MapHandles = DirectHandleSmallVector<Map, 4>;

impl MapHandles {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { SmallVector::empty(&raw const (*this).backing) }
}

impl<T: Copy> DirectHandleSmallVector<T, 4> {
    #[inline]
    pub unsafe fn index(this: *const Self, n: usize) -> *const DirectHandle<T> {
        SmallVector::index(&raw const (*this).backing, n) as *const DirectHandle<T>
    }
}

impl<T: Copy> DirectHandleSmallVector<T, 8> {
    #[inline]
    pub unsafe fn emplace_back<Args0: Copy>(this: *mut Self, args: *mut DirectHandle<T>) {
        SmallVector::emplace_back_4::<Args0, _>(&raw mut (*this).backing, args);
    }
}

impl DirectHandleSmallVector<Object, 8> {
    #[inline]
    pub unsafe fn emplace_back_string(this: *mut Self, args: *mut DirectHandle<String>) {
        <SmallVector<DirectHandleUnchecked<Object>, 8>>::emplace_back_object(&raw mut (*this).backing, args);
    }
}

impl<T: Copy, const SIZE: usize> rt::Destroy for DirectHandleSmallVector<T, SIZE> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleSmallVector<T, SIZE>) { DirectHandleSmallVector::destroy(this) }
}

impl<T: Copy, const SIZE: usize> Data<*mut DirectHandleSmallVector<T, SIZE>, *mut DirectHandle<T>>
    for DirectHandleSmallVector<T, SIZE>
{
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut DirectHandle<T> { DirectHandleSmallVector::<T, SIZE>::data(this) }
}

impl<T: Copy, const SIZE: usize> Size for DirectHandleSmallVector<T, SIZE> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { DirectHandleSmallVector::<T, SIZE>::size(this) }
}

#[inline(always)]
pub unsafe fn direct_handle<T: Copy>(handle: Handle<T>) -> DirectHandle<T> { DirectHandle::from_handle(handle) }

impl HandleBase {
    #[inline(always)]
    pub unsafe fn with_object(object: usize, isolate: *mut Isolate) -> Self {
        Self { location: HandleScope::create_handle(isolate, object) }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate(object: usize, isolate: *mut LocalIsolate) -> Self {
        Self { location: LocalHandleScope::get_handle(LocalIsolate::heap_mut(isolate), object) }
    }

    #[inline(always)]
    pub unsafe fn with_object_and_local_heap(object: usize, local_heap: *mut LocalHeap) -> Self {
        Self { location: LocalHandleScope::get_handle(local_heap, object) }
    }

    /// Check if this handle refers to the exact same object as the other handle.
    #[inline(always)]
    pub unsafe fn is_identical_to_handle_base(self, that: Self) -> bool {
        if self.location == that.location {
            return true;
        }
        if self.location.is_null() || that.location.is_null() {
            return false;
        }
        TaggedObject::with_usize(*self.location).base.eq(TaggedObject::with_usize(*that.location).base)
    }
}

#[inline]
pub unsafe fn is<T_2: Copy, U: Copy, T: Copy>(value: Handle<U>) -> bool
where
    T: Is<T_2, U, (), (), (), (), (), (), false>,
    Handle<U>: Deref<T>,
{
    <T as Is<T_2, U, (), (), (), (), (), (), false>>::is(<Handle<U> as Deref<T>>::deref(value))
}

#[inline]
pub unsafe fn is_2<T: Copy, U: Copy, V: Copy>(value: Handle<U>) -> bool
where
    V: AllowFrom<TaggedHeapObject, ()>,
{
    casting::is_2::<T, _, _, V, ()>(value.deref())
}

#[inline]
pub unsafe fn is_js_any<T: Copy, U: Copy>(value: Handle<JSAny>) -> bool
where
    U: AllowFrom<TaggedObject, ()>,
{
    is_union_tagged::<T, _, _, U, ()>(value.deref_2())
}

#[inline]
pub unsafe fn is_in_state<T: Copy, U: Copy>(value: Handle<U>) -> bool
where
    CastTraitsInState<T>: AllowFromModule<U>,
{
    casting::is_in_state::<T, _>(value.deref())
}

pub trait Is<T, U, V, W, X, Y, Z, T2, const N: bool>: Sized {
    unsafe fn is(value: Self) -> bool;
}

#[inline]
pub unsafe fn unchecked_cast<To: Copy, From: Copy>(value: Handle<From>) -> Handle<To> {
    Handle::with_location(value.base.location())
}

impl<To: Copy, From: Copy> UncheckedCast<Handle<To>, To, From> for Handle<From> {
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> Handle<To> { unchecked_cast::<To, From>(value) }
}

impl<T: Copy> Handle<ReadOnly<T>> {
    #[inline(always)]
    pub unsafe fn with_object_read_only(object: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.base.base.ptr(), isolate), _of: PhantomData }
    }
}

impl<T: Copy> compiler::New<Tagged<T>, *mut Isolate> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, isolate: *mut Isolate) -> Self { Handle::<T>::with_object(object, isolate) }
}

rt::forward!(Handle<HeapObject> as compiler::New<TaggedHeapObject, *mut Isolate>: new(object: TaggedHeapObject, isolate: *mut Isolate) -> Self = Self::with_object_heap_object);
rt::forward!(Handle<Object> as compiler::New<TaggedObject, *mut Isolate>: new(object: TaggedObject, isolate: *mut Isolate) -> Self = Self::with_object_object);

impl<T: Copy> compiler::New<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, *mut Isolate> for Handle<ReadOnly<T>> {
    #[inline(always)]
    unsafe fn new(object: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, isolate: *mut Isolate) -> Self {
        Handle::<ReadOnly<T>>::with_object_read_only(object, isolate)
    }
}

rt::forward!(Handle<Smi> as compiler::New<TaggedSmi, *mut Isolate>: new(object: TaggedSmi, isolate: *mut Isolate) -> Self = Self::with_object_smi);

impl<T: Copy> compiler::New<TaggedUnion<T>, *mut Isolate> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T>, isolate: *mut Isolate) -> Self {
        Handle::<T>::with_object_tagged_2(object, isolate)
    }
}

impl<T: Copy> compiler::New<TaggedUnion<T, TaggedObject>, *mut Isolate> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T, TaggedObject>, isolate: *mut Isolate) -> Self {
        Handle::<T>::with_object_tagged(object, isolate)
    }
}

impl Handle<ReadOnly<Undefined>> {
    #[inline(always)]
    pub unsafe fn with_object_local_isolate_undefined(
        object: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
        isolate: *mut LocalIsolate,
    ) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.base.base.base.ptr(), isolate), _of: PhantomData }
    }
}

impl<T: Copy> compiler::New<Tagged<T>, *mut LocalIsolate> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, isolate: *mut LocalIsolate) -> Self {
        Handle::<T>::with_object_local_isolate(object, isolate)
    }
}

rt::forward!(Handle<HeapObject> as compiler::New<TaggedHeapObject, *mut LocalIsolate>: new(object: TaggedHeapObject, isolate: *mut LocalIsolate) -> Self = Self::with_object_local_isolate_heap_object);
rt::forward!(Handle<Object> as compiler::New<TaggedObject, *mut LocalIsolate>: new(object: TaggedObject, isolate: *mut LocalIsolate) -> Self = Self::with_object_local_isolate_object);
rt::forward!(Handle<ReadOnly<Undefined>> as compiler::New<TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>, *mut LocalIsolate>: new(object: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>, isolate: *mut LocalIsolate) -> Self = Self::with_object_local_isolate_undefined);
rt::forward!(Handle<Smi> as compiler::New<TaggedSmi, *mut LocalIsolate>: new(object: TaggedSmi, isolate: *mut LocalIsolate) -> Self = Self::with_object_local_isolate_smi);

impl<T: Copy> compiler::New<Tagged<T>, *mut LocalHeap> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, local_heap: *mut LocalHeap) -> Self {
        Handle::<T>::with_object_and_local_heap(object, local_heap)
    }
}

rt::forward!(Handle<HeapObject> as compiler::New<TaggedHeapObject, *mut LocalHeap>: new(object: TaggedHeapObject, local_heap: *mut LocalHeap) -> Self = Self::with_object_and_local_heap_heap_object);
rt::forward!(Handle<Object> as compiler::New<TaggedObject, *mut LocalHeap>: new(object: TaggedObject, local_heap: *mut LocalHeap) -> Self = Self::with_object_and_local_heap_object);
#[cfg(feature = "unittests")]
rt::forward!(Handle<Smi> as compiler::New<TaggedSmi, *mut LocalHeap>: new(object: TaggedSmi, local_heap: *mut LocalHeap) -> Self = Self::with_object_and_local_heap_smi);

#[inline(always)]
pub unsafe fn handle<T_2: Copy, T: Copy>(object: T, isolate: *mut Isolate) -> Handle<T_2>
where
    Handle<T_2>: compiler::New<T, *mut Isolate>,
{
    <Handle<T_2> as compiler::New<T, *mut Isolate>>::new(object, isolate)
}

impl<T_2: Copy, T: Copy> modules::Handle<Isolate, T_2> for T
where
    Handle<T_2>: compiler::New<Self, *mut Isolate>,
{
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: *mut Isolate) -> Handle<T_2> { handle::<T_2, T>(object, isolate) }
}

#[inline(always)]
pub unsafe fn handle_local_isolate<T_2: Copy, T: Copy>(object: T, isolate: *mut LocalIsolate) -> Handle<T_2>
where
    Handle<T_2>: compiler::New<T, *mut LocalIsolate>,
{
    <Handle<T_2> as compiler::New<T, *mut LocalIsolate>>::new(object, isolate)
}

impl<T_2: Copy, T: Copy> modules::Handle<LocalIsolate, T_2> for T
where
    Handle<T_2>: compiler::New<Self, *mut LocalIsolate>,
{
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: *mut LocalIsolate) -> Handle<T_2> {
        handle_local_isolate::<T_2, T>(object, isolate)
    }
}

#[inline(always)]
pub unsafe fn handle_local_heap<T_2: Copy, T: Copy>(object: T, local_heap: *mut LocalHeap) -> Handle<T_2>
where
    Handle<T_2>: compiler::New<T, *mut LocalHeap>,
{
    <Handle<T_2> as compiler::New<T, *mut LocalHeap>>::new(object, local_heap)
}

#[inline(always)]
pub unsafe fn handle_ptr<T: Copy>(object: *const T, isolate: *mut Isolate) -> Handle<T> {
    handle::<T, Tagged<T>>(Tagged::from_ptr(object), isolate)
}

impl<T: Copy> factory_base::Handle<Isolate, T> for *const T {
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: *mut Isolate) -> Handle<T> { handle_ptr::<T>(object, isolate) }
}

#[inline(always)]
pub unsafe fn handle_ptr_local_isolate<T: Copy>(object: *const T, isolate: *mut LocalIsolate) -> Handle<T> {
    handle_local_isolate::<T, Tagged<T>>(Tagged::from_ptr(object), isolate)
}

impl<T: Copy> factory_base::Handle<LocalIsolate, T> for *const T {
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: *mut LocalIsolate) -> Handle<T> {
        handle_ptr_local_isolate::<T>(object, isolate)
    }
}

#[inline]
pub unsafe fn print_code(os: *mut ostream, handle: Handle<Code>) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref().base.base))
}

#[inline]
pub unsafe fn print_feedback_cell(os: *mut ostream, handle: Handle<FeedbackCell>) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref().base.base))
}

#[inline]
pub unsafe fn print_function_template_info(os: *mut ostream, handle: Handle<FunctionTemplateInfo>) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref().base.base))
}

#[inline]
pub unsafe fn print_heap_object(os: *mut ostream, handle: Handle<HeapObject>) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref_heap_object().base))
}

#[inline]
pub unsafe fn print_js_object(os: *mut ostream, handle: Handle<JSObject>) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref().base.base))
}

#[inline]
pub unsafe fn print_map(os: *mut ostream, handle: Handle<Map>) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref().base.base))
}

#[inline]
pub unsafe fn print_name(os: *mut ostream, handle: Handle<Name>) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref().base.base))
}

#[inline]
pub unsafe fn print_object(os: *mut ostream, handle: Handle<Object>) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref_object().base))
}

#[inline]
pub unsafe fn print_shared_function_info(os: *mut ostream, handle: Handle<SharedFunctionInfo>) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref().base.base))
}

#[inline]
pub unsafe fn print_map_union(os: *mut ostream, handle: Handle<UnionContextCell>) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref_3().base.base))
}

rt::forward!(*mut ostream as OpShl<Handle<Code>, Code>: op_shl(os: Self, handle: Handle<Code>) -> Self = print_code);
rt::forward!(*mut ostream as OpShl<Handle<FeedbackCell>, FeedbackCell>: op_shl(os: Self, handle: Handle<FeedbackCell>) -> Self = print_feedback_cell);
rt::forward!(*mut ostream as OpShl<Handle<HeapObject>, HeapObject>: op_shl(os: Self, handle: Handle<HeapObject>) -> Self = print_heap_object);
rt::forward!(*mut ostream as OpShl<Handle<JSObject>, JSObject>: op_shl(os: Self, handle: Handle<JSObject>) -> Self = print_js_object);
rt::forward!(*mut ostream as OpShl<Handle<Map>, Map>: op_shl(os: Self, handle: Handle<Map>) -> Self = print_map);
rt::forward!(*mut ostream as OpShl<Handle<SharedFunctionInfo>, SharedFunctionInfo>: op_shl(os: Self, handle: Handle<SharedFunctionInfo>) -> Self = print_shared_function_info);
rt::forward!(*mut ostream as OpShl<Handle<UnionContextCell>, UnionContextCell>: op_shl(os: Self, handle: Handle<UnionContextCell>) -> Self = print_map_union);

#[inline]
pub unsafe fn is_direct_handle<T_2: Copy, U: Copy, T: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    value: DirectHandle<U>,
) -> bool
where
    T: Is<T_2, U, V, W, (), X, Y, (), false>,
    DirectHandle<U>: Deref<T>,
{
    <T as Is<T_2, U, V, W, (), X, Y, (), false>>::is(<DirectHandle<U> as Deref<T>>::deref(value))
}

#[inline]
pub unsafe fn is_direct_handle_union<T_2: Copy, U: Copy, T: Copy, V: Copy>(value: DirectHandle<U>) -> bool
where
    V: AllowFrom<T, ()>,
    DirectHandle<U>: Deref<TaggedUnion<U, T>>,
{
    is_union_tagged::<T_2, _, _, V, ()>(<DirectHandle<U> as Deref<TaggedUnion<U, T>>>::deref(value))
}

#[inline]
pub unsafe fn is_direct_handle_2<T: Copy, U: Copy, V: Copy>(value: DirectHandle<U>) -> bool
where
    V: AllowFrom<TaggedHeapObject, ()>,
{
    casting::is_2::<T, _, _, V, ()>(value.deref())
}

#[inline]
pub unsafe fn is_direct_handle_in_state<U: Copy>(value: DirectHandle<U>) -> bool
where
    CastTraitsInState<
        InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
    >: AllowFromModule<U>,
{
    casting::is_in_state::<
        InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
        _,
    >(value.deref())
}

#[inline]
pub unsafe fn unchecked_cast_direct_handle<To: Copy, From: Copy>(value: DirectHandle<From>) -> DirectHandle<To> {
    DirectHandle::from_handle(unchecked_cast::<To, _>(value.handle))
}

impl<To: Copy, From: Copy> UncheckedCast<DirectHandle<To>, To, From> for DirectHandle<From> {
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> DirectHandle<To> { unchecked_cast_direct_handle::<To, From>(value) }
}

#[inline]
pub unsafe fn print_property_cell(os: *mut ostream, handle: DirectHandle<PropertyCell>) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref().base.base))
}

#[inline]
pub unsafe fn print_shared_function_info_direct_handle(
    os: *mut ostream,
    handle: DirectHandle<SharedFunctionInfo>,
) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref().base.base))
}

#[inline]
pub unsafe fn print_string(os: *mut ostream, handle: DirectHandle<String>) -> *mut ostream {
    print_brief(os, &Brief::new(handle.deref().base.base))
}

rt::forward!(*mut ostream as OpShl<DirectHandle<PropertyCell>, PropertyCell>: op_shl(os: Self, handle: DirectHandle<PropertyCell>) -> Self = print_property_cell);
rt::forward!(*mut ostream as OpShl<DirectHandle<String>, String>: op_shl(os: Self, handle: DirectHandle<String>) -> Self = print_string);

#[inline(always)]
pub unsafe fn direct_handle_tagged<T_2: Copy, T: Copy>(object: T, isolate: *mut Isolate) -> DirectHandle<T_2>
where
    DirectHandle<T_2>: compiler::New<T, *mut Isolate>,
{
    <DirectHandle<T_2> as compiler::New<T, *mut Isolate>>::new(object, isolate)
}

impl<T_2: Copy, T: Copy> ast::DirectHandle<Isolate, T_2> for T
where
    DirectHandle<T_2>: compiler::New<Self, *mut Isolate>,
{
    #[inline(always)]
    unsafe fn direct_handle(object: Self, isolate: *mut Isolate) -> DirectHandle<T_2> {
        direct_handle_tagged::<T_2, T>(object, isolate)
    }
}

#[inline(always)]
pub unsafe fn direct_handle_tagged_local_isolate<T_2: Copy, T: Copy>(
    object: T,
    isolate: *mut LocalIsolate,
) -> DirectHandle<T_2>
where
    Handle<T_2>: compiler::New<T, *mut LocalIsolate>,
{
    DirectHandle::<T_2>::with_object_local_isolate::<T>(object, isolate)
}

impl<T_2: Copy, T: Copy> ast::DirectHandle<LocalIsolate, T_2> for T
where
    Handle<T_2>: compiler::New<Self, *mut LocalIsolate>,
{
    #[inline(always)]
    unsafe fn direct_handle(object: Self, isolate: *mut LocalIsolate) -> DirectHandle<T_2> {
        direct_handle_tagged_local_isolate::<T_2, T>(object, isolate)
    }
}

#[inline(always)]
pub unsafe fn direct_handle_tagged_local_heap<T: Copy>(
    object: Tagged<T>,
    local_heap: *mut LocalHeap,
) -> DirectHandle<T> {
    DirectHandle::<T>::with_object_and_local_heap::<Tagged<T>>(object, local_heap)
}

#[inline(always)]
pub unsafe fn direct_handle_ptr<T: Copy>(object: *const T, isolate: *mut Isolate) -> DirectHandle<T> {
    direct_handle_tagged::<T, Tagged<T>>(Tagged::from_ptr(object), isolate)
}

impl<T: Copy> factory_base::DirectHandle<Isolate, T> for *const T {
    #[inline(always)]
    unsafe fn direct_handle(object: Self, isolate: *mut Isolate) -> DirectHandle<T> {
        direct_handle_ptr::<T>(object, isolate)
    }
}

#[inline(always)]
pub unsafe fn direct_handle_ptr_local_isolate<T: Copy>(
    object: *const T,
    isolate: *mut LocalIsolate,
) -> DirectHandle<T> {
    direct_handle_tagged_local_isolate::<T, Tagged<T>>(Tagged::from_ptr(object), isolate)
}

impl<T: Copy> factory_base::DirectHandle<LocalIsolate, T> for *const T {
    #[inline(always)]
    unsafe fn direct_handle(object: Self, isolate: *mut LocalIsolate) -> DirectHandle<T> {
        direct_handle_ptr_local_isolate::<T>(object, isolate)
    }
}

impl HandleScope {
    #[inline(always)]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        rt::dcheck!(LocalHeap::is_main_thread(LocalHeap::current()));
        let data = Isolate::handle_scope_data(isolate);
        let this = Self { isolate, prev_next: (*data).next, prev_limit: (*data).limit };
        (*data).level_ = (*data).level_.wrapping_add(1);
        this
    }
}

rt::forward!(HandleScope as NewWithZone<*mut Isolate, (), false, (), (), false>: new(isolate: *mut Isolate) -> Self = Self::new);

impl HandleScope {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let this = Self { isolate: (*other).isolate, prev_next: (*other).prev_next, prev_limit: (*other).prev_limit };
        (*other).isolate = ptr::null_mut();
        this
    }

    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).isolate.is_null() {
            return;
        }
        Self::close_scope((*this).isolate, (*this).prev_next, (*this).prev_limit);
    }
}

rt::forward!(HandleScope as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl HandleScope {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if (*this).isolate.is_null() {
            (*this).isolate = (*other).isolate;
        } else {
            rt::dcheck!((*this).isolate == (*other).isolate);
            Self::close_scope((*this).isolate, (*this).prev_next, (*this).prev_limit);
        }
        (*this).prev_next = (*other).prev_next;
        (*this).prev_limit = (*other).prev_limit;
        (*other).isolate = ptr::null_mut();
        this
    }

    /// Close the handle scope resetting limits to a previous state.
    #[inline(always)]
    pub unsafe fn close_scope(isolate: *mut Isolate, mut prev_next: *mut usize, prev_limit: *mut usize) {
        rt::dcheck!(!isolate.is_null());
        let current = Isolate::handle_scope_data(isolate);
        swap_mut(&raw mut (*current).next, &raw mut prev_next);
        (*current).level_ = (*current).level_.wrapping_sub(1);
        let mut limit = prev_next;
        if (*current).limit != prev_limit {
            (*current).limit = prev_limit;
            limit = prev_limit;
            Self::delete_extensions(isolate);
        }
    }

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
    pub unsafe fn close_and_escape<T: Copy, U: Copy>(this: *mut Self, handle_value: T) -> T
    where
        T: Deref<U> + compiler::New<U, *mut Isolate>,
    {
        let current = Isolate::handle_scope_data((*this).isolate);
        let value = <T as Deref<U>>::deref(handle_value);
        // Throw away all handles in the current scope.
        Self::close_scope((*this).isolate, (*this).prev_next, (*this).prev_limit);
        // Allocate one handle in the parent scope.
        // DCHECK(current->level > current->sealed_level);
        let result = <T as compiler::New<U, *mut Isolate>>::new(value, (*this).isolate);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next = (*current).next;
        (*this).prev_limit = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    /// Creates a new handle with the given value.
    #[inline(always)]
    pub unsafe fn create_handle(isolate: *mut Isolate, value: usize) -> *mut usize {
        // DCHECK(AllowHandleAllocation::is_allowed());
        rt::dcheck!(isolate == Isolate::try_get_current());
        let data = Isolate::handle_scope_data(isolate);
        let result = (*data).next;
        if result == (*data).limit {
            return Self::extend_and_create_handle(isolate, value);
        }
        Self::create_handle_unchecked(data, result, value)
    }

    #[inline(always)]
    pub unsafe fn create_handle_unchecked(data: *mut HandleScopeData, result: *mut usize, value: usize) -> *mut usize {
        rt::dcheck!((result as usize) < (*data).limit as usize);
        (*data).next = (result as usize).wrapping_add(size_of::<usize>()) as *mut usize;
        *result = value;
        result
    }

    pub unsafe fn number_of_handles(isolate: *mut Isolate) -> i32 {
        let impl_ = Isolate::handle_scope_implementer(isolate);
        let n = DetachableVectorBase::size(HandleScopeImplementer::blocks(impl_) as *const DetachableVectorBase) as i32;
        if n == 0 {
            return 0;
        }
        n.wrapping_sub(1).wrapping_mul(HANDLE_BLOCK_SIZE).wrapping_add(rt::ptr_diff(
            (*Isolate::handle_scope_data(isolate)).next,
            *DetachableVector::back(HandleScopeImplementer::blocks(impl_)),
        ) as i32)
    }

    #[inline(never)]
    pub unsafe fn extend(isolate: *mut Isolate) -> *mut usize {
        let current = Isolate::handle_scope_data(isolate);
        let mut result = (*current).next;
        rt::dcheck!(result == (*current).limit);
        // Make sure there's at least one scope on the stack and that the
        // top of the scope stack isn't a barrier.
        if !Utils::api_check(
            (*current).level_ != (*current).sealed_level,
            c"v8::HandleScope::CreateHandle()".as_ptr(),
            c"Cannot create a handle without a HandleScope".as_ptr(),
        ) {
            return ptr::null_mut();
        }
        let impl_ = Isolate::handle_scope_implementer(isolate);
        // If there's more room in the last block, we use that. This is used
        // for fast creation of scopes after scope barriers.
        if !DetachableVectorBase::empty(HandleScopeImplementer::blocks(impl_) as *const DetachableVectorBase) {
            let limit =
                (*DetachableVector::back(HandleScopeImplementer::blocks(impl_))).offset(HANDLE_BLOCK_SIZE as isize);
            if (*current).limit != limit {
                (*current).limit = limit;
                rt::dcheck!(rt::ptr_diff(limit, (*current).next) < HANDLE_BLOCK_SIZE as isize);
            }
        }
        // If we still haven't found a slot for the handle, we extend the
        // current handle scope by allocating a new handle block.
        if result == (*current).limit {
            // If there's a spare block, use it for growing the current scope.
            result = HandleScopeImplementer::get_spare_or_new_block(impl_);
            // Add the extension to the global list of blocks, but count the
            // extension as part of the current scope.
            DetachableVector::push_back(HandleScopeImplementer::blocks(impl_), &raw const result);
            (*current).limit = result.offset(HANDLE_BLOCK_SIZE as isize);
        }
        result
    }

    #[inline(never)]
    pub unsafe fn extend_and_create_handle(isolate: *mut Isolate, value: usize) -> *mut usize {
        let result = Self::extend(isolate);
        let data = Isolate::handle_scope_data(isolate);
        Self::create_handle_unchecked(data, result, value)
    }

    pub unsafe fn delete_extensions(isolate: *mut Isolate) {
        let current = Isolate::handle_scope_data(isolate);
        HandleScopeImplementer::delete_extensions(Isolate::handle_scope_implementer(isolate), (*current).limit);
    }

    pub unsafe fn current_level_address(isolate: *mut Isolate) -> usize {
        &raw mut (*Isolate::handle_scope_data(isolate)).level_ as usize
    }

    pub unsafe fn current_next_address(isolate: *mut Isolate) -> usize {
        &raw mut (*Isolate::handle_scope_data(isolate)).next as usize
    }

    pub unsafe fn current_limit_address(isolate: *mut Isolate) -> usize {
        &raw mut (*Isolate::handle_scope_data(isolate)).limit as usize
    }
}
