// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.cc, src/handles/handles.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope;
use crate::include::v8_local_handle;
use crate::include::v8_internal::{HandleScopeData, WrappedIterator};
use crate::include::v8_local_handle::{Data, Size};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::ostream::basic_ostream;
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::utility::swap_ref;
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::base::address_region;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::{Construct_2, SmallVector};
use crate::src::common::globals::HeapObjectReferenceType;
#[cfg(feature = "v8")]
use crate::include::v8_handle_base::{StackAllocated, no_checking_tag};
#[cfg(feature = "v8")]
use crate::src::api::api::Utils;
#[cfg(feature = "v8")]
use crate::src::copies::handles::handles::{print_heap_object, print_map};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::execution::local_isolate::LocalIsolate;
#[cfg(feature = "v8")]
use crate::src::handles::handle_scope_implementer::{HANDLE_BLOCK_SIZE, HandleScopeImplementer};
#[cfg(feature = "v8")]
use crate::src::handles::local_handles::LocalHandleScope;
#[cfg(feature = "v8")]
use crate::src::heap::heap_layout::AllowFrom;
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::LocalHeap;
#[cfg(feature = "v8")]
use crate::src::objects::{casting, module};
#[cfg(feature = "v8")]
use crate::src::objects::allocation_site::AllocationSite;
#[cfg(feature = "v8")]
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo};
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::bytecode_array::BytecodeArray;
#[cfg(feature = "v8")]
use crate::src::objects::casting::{CastTraitsImpl, Is, is_2, is_union_tagged};
#[cfg(feature = "v8")]
use crate::src::objects::cell::Cell;
#[cfg(feature = "v8")]
use crate::src::objects::code::Code;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::dictionary::{
    GlobalDictionary, NameDictionary, NumberDictionary, SimpleNameDictionary, SimpleNumberDictionary,
};
#[cfg(feature = "v8")]
use crate::src::objects::feedback_cell::FeedbackCell;
#[cfg(feature = "v8")]
use crate::src::objects::field_type::FieldType;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedIntegerArrayBase, TrustedByteArray};
#[cfg(feature = "v8")]
use crate::src::objects::foreign::Foreign;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::hole::TheHole;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
#[cfg(feature = "v8")]
use crate::src::objects::js_collection::{JSMap, JSSet};
#[cfg(feature = "v8")]
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
#[cfg(feature = "v8")]
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
#[cfg(feature = "v8")]
use crate::src::objects::js_number_format::JSNumberFormat;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
#[cfg(feature = "v8")]
use crate::src::objects::js_promise::JSPromise;
#[cfg(feature = "v8")]
use crate::src::objects::js_proxy::JSProxy;
#[cfg(feature = "v8")]
use crate::src::objects::js_regexp::JSRegExp;
#[cfg(feature = "v8")]
use crate::src::objects::js_temporal_objects::{
    JSTemporalInstant, JSTemporalPlainDate, JSTemporalPlainMonthDay, JSTemporalPlainTime, JSTemporalPlainYearMonth,
    JSTemporalZonedDateTime,
};
#[cfg(feature = "v8")]
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::module::{
    CastTraitsInState, JSModuleNamespace, Module, ModuleInState, ModuleInStateLinkedModule,
    ModuleInStateLinkingSourceTextModule, ModuleInState_2, ModuleStatus,
};
#[cfg(feature = "v8")]
use crate::src::objects::name::{Name, Symbol};
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Brief, Object, print_brief};
#[cfg(feature = "v8")]
use crate::src::objects::oddball::{Boolean, Null, True, Undefined};
#[cfg(feature = "v8")]
use crate::src::objects::promise::PromiseReaction;
#[cfg(feature = "v8")]
use crate::src::objects::property_cell::PropertyCell;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::{
    InterpreterData, SharedFunctionInfo, UncompiledDataWithPreparseData, UncompiledDataWithPreparseDataAndJob,
    UncompiledDataWithoutPreparseDataWithJob,
};
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::{ExternalString, InternalizedString, SeqOneByteString, SeqTwoByteString, String};
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
#[cfg(feature = "v8")]
use crate::src::objects::synthetic_module::SyntheticModule;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedFixedArrayReadOnly, TaggedHeapObject, TaggedInternalizedString, TaggedNullReadOnly,
    TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUndefinedReadOnly, TaggedUnion,
};
#[cfg(feature = "v8")]
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo};
#[cfg(feature = "v8")]
use crate::src::objects::union::{
    Union, UnionHeapNumberBigInt, UnionHeapNumberFunctionTemplateInfo, UnionJSFunctionJSBoundFunction,
    UnionPropertyCell,
};
#[cfg(feature = "v8")]
use crate::src::utils::detachable_vector::{DetachableVector, DetachableVectorBase};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmExceptionPackage, WasmExportedFunction, WasmImportData, WasmInstanceObject,
    WasmMemoryObject, WasmNull, WasmTagObject, WasmTrustedInstanceData,
};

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
    #[cfg(feature = "v8")]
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
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "v8")]
pub type HandleByteArrayFixedInt32Array = Handle<FixedIntegerArrayBase<i32, ByteArray>>;

#[cfg(feature = "v8")]
pub type HandleByteArrayFixedUInt32Array = Handle<FixedIntegerArrayBase<u32, ByteArray>>;

#[cfg(feature = "v8")]
pub type HandleTrustedByteArray = Handle<FixedIntegerArrayBase<usize, TrustedByteArray>>;

#[cfg(feature = "v8")]
pub type HandleByteArrayFixedUInt16Array = Handle<FixedIntegerArrayBase<u16, ByteArray>>;

#[cfg(feature = "v8")]
pub type HandleEvaluatedModule = Handle<ModuleInState<Module, { ModuleStatus::Evaluated as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleEvaluatedErrorModule = Handle<ModuleInState<Module, { ModuleStatus::EvaluatedError as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleEvaluatingModule = Handle<ModuleInState<Module, { ModuleStatus::Evaluating as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleEvaluatingAsyncModule = Handle<ModuleInState<Module, { ModuleStatus::EvaluatingAsync as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleFirst = Handle<ModuleInState<Module, { ModuleStatus::Unlinked as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleLinkedModule = Handle<ModuleInState<Module, { ModuleStatus::Linked as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleLinkingModule = Handle<ModuleInState<Module, { ModuleStatus::Linking as i32 }>>;

#[cfg(feature = "v8")]
pub type HandlePreLinkingModule = Handle<ModuleInState<Module, { ModuleStatus::PreLinking as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleEvaluatedSourceTextModule = Handle<ModuleInState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleEvaluatedErrorSourceTextModule =
    Handle<ModuleInState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleEvaluatingSourceTextModule =
    Handle<ModuleInState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleEvaluatingAsyncSourceTextModule =
    Handle<ModuleInState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleLinkedSourceTextModule = Handle<ModuleInState<SourceTextModule, { ModuleStatus::Linked as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleLinkingSourceTextModule = Handle<ModuleInState<SourceTextModule, { ModuleStatus::Linking as i32 }>>;

#[cfg(feature = "v8")]
pub type HandlePreLinkingSourceTextModule =
    Handle<ModuleInState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleEvaluatedSyntheticModule = Handle<ModuleInState<SyntheticModule, { ModuleStatus::Evaluated as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleEvaluatedErrorSyntheticModule =
    Handle<ModuleInState<SyntheticModule, { ModuleStatus::EvaluatedError as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleEvaluatingSyntheticModule = Handle<ModuleInState<SyntheticModule, { ModuleStatus::Evaluating as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleLinkedSyntheticModule = Handle<ModuleInState<SyntheticModule, { ModuleStatus::Linked as i32 }>>;

#[cfg(feature = "v8")]
pub type HandlePreLinkingSyntheticModule = Handle<ModuleInState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>>;

#[cfg(feature = "v8")]
pub type HandleFixedArrayByteArray = Handle<Union<ByteArray, FixedArray>>;

#[cfg(feature = "v8")]
pub type HandleInterpreterData = Handle<Union<BytecodeArray, InterpreterData>>;

#[cfg(feature = "v8")]
pub type HandleBytecodeArray = Handle<Union<Code, BytecodeArray>>;

#[cfg(feature = "v8")]
pub type HandleNullFunctionTemplateInfo = Handle<Union<FunctionTemplateInfo, Null>>;

#[cfg(feature = "v8")]
pub type HandleUninitializedHeapNumber = Handle<Union<HeapNumber, UninitializedHeapNumber>>;

#[cfg(feature = "v8")]
pub type HandleUndefinedJSArrayBuffer = Handle<Union<JSArrayBuffer, Undefined>>;

#[cfg(feature = "v8")]
pub type HandleJSProxy = Handle<Union<JSObject, JSProxy>>;

#[cfg(feature = "v8")]
pub type HandleTheHole = Handle<Union<JSObject, TheHole>>;

#[cfg(feature = "v8")]
pub type HandleUndefinedJSObjectOrUndefined = Handle<Union<JSObject, Undefined>>;

#[cfg(feature = "v8")]
pub type HandleNullJSPrototype = Handle<Union<JSReceiver, Null>>;

#[cfg(feature = "v8")]
pub type HandleUndefinedJSReceiver = Handle<Union<JSReceiver, Undefined>>;

#[cfg(feature = "v8")]
pub type HandleNullJSTemporalZonedDateTime = Handle<Union<JSTemporalZonedDateTime, Null>>;

#[cfg(feature = "v8")]
pub type HandlePropertyCell = Handle<Union<Map, PropertyCell>>;

#[cfg(feature = "v8")]
pub type HandleScript = Handle<Union<SharedFunctionInfo, Script>>;

#[cfg(feature = "v8")]
pub type HandleAllocationSite = Handle<Union<Smi, AllocationSite>>;

#[cfg(feature = "v8")]
pub type HandleCell = Handle<Union<Smi, Cell>>;

#[cfg(feature = "v8")]
pub type HandleFixedArraySmi = Handle<Union<Smi, FixedArray>>;

#[cfg(feature = "v8")]
pub type HandleForeign = Handle<Union<Smi, Foreign>>;

#[cfg(feature = "v8")]
pub type HandleHeapNumber = Handle<Union<Smi, HeapNumber>>;

#[cfg(feature = "v8")]
pub type HandleJSFunction = Handle<Union<Smi, JSFunction>>;

#[cfg(feature = "v8")]
pub type HandlePromiseReaction = Handle<Union<Smi, PromiseReaction>>;

#[cfg(feature = "v8")]
pub type HandleUndefinedString = Handle<Union<String, Undefined>>;

#[cfg(feature = "v8")]
pub type HandleJSObject = Handle<Union<TheHole, JSObject>>;

#[cfg(feature = "v8")]
pub type HandleUncompiledDataWithoutPreparseDataWithJob =
    Handle<Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>>;

#[cfg(feature = "v8")]
pub type HandleUncompiledDataWithPreparseData =
    Handle<Union<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>>;

#[cfg(feature = "v8")]
pub type HandleAccessCheckInfo = Handle<Union<Undefined, AccessCheckInfo>>;

#[cfg(feature = "v8")]
pub type HandleFixedArrayUndefined = Handle<Union<Undefined, FixedArray>>;

#[cfg(feature = "v8")]
pub type HandleFunctionTemplateInfo = Handle<Union<Undefined, FunctionTemplateInfo>>;

#[cfg(feature = "v8")]
pub type HandleInterceptorInfo = Handle<Union<Undefined, InterceptorInfo>>;

#[cfg(feature = "v8")]
pub type HandleObjectTemplateInfo = Handle<Union<Undefined, ObjectTemplateInfo>>;

#[cfg(feature = "v8")]
pub type HandleString = Handle<Union<Undefined, String>>;

#[cfg(feature = "v8")]
pub type HandleWasmImportData = Handle<Union<WasmTrustedInstanceData, WasmImportData>>;

/// Provide function object for location equality comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleEqualTo<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> HandleHash<T> {
    #[inline(always)]
    pub unsafe fn call(self, handle: Handle<T>) -> usize { rt::zeroed!(hash<usize>).call(handle.base.address()) }
}

impl<T: Copy> Handle<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self { base: HandleBase::new(std::ptr::null_mut::<usize>()), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_location(location: *mut usize) -> Self {
        Self { base: HandleBase::new(location), _of: std::marker::PhantomData }
    }

    /// Constructor for handling automatic up casting.
    /// Ex. Handle<JSFunction> can be passed when Handle<Object> is expected.
    #[inline(always)]
    pub unsafe fn from_handle<S: Copy>(handle: Handle<S>) -> Self {
        Self { base: handle.base, _of: std::marker::PhantomData }
    }

    /// Access a member of the T object referenced by this handle.
    ///
    /// This is actually a double dereference -- first it dereferences the Handle
    /// pointing to a Tagged<T>, and then continues through Tagged<T>::operator->.
    /// This means that this is only permitted for Tagged<T> with an operator->,
    /// i.e. for on-heap object T.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn arrow(self) -> Tagged<T> {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.deref()
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn arrow_2(self) -> TaggedUnion<T> {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.deref_2()
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn deref(self) -> Tagged<T> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        <Tagged<T>>::with_ptr(*self.base.location())
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn deref_2(self) -> TaggedUnion<T> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        <TaggedUnion<T>>::with_ptr_2(*self.base.location())
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn deref_3(self) -> TaggedUnion<T, TaggedObject> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        TaggedUnion::<T, TaggedObject>::with_ptr_2(*self.base.location())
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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn patch_value(this: *mut Self, new_value: Tagged<T>) {
        *(*this).base.location = new_value.base.base.ptr();
    }

    /// Allocate a new handle for the object.
    /// Allocate a new handle for the object, do not canonicalize.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn make(object: Tagged<T>, isolate: *mut Isolate) -> Self {
        Self::with_location(HandleScope::create_handle(isolate, object.base.base.ptr()))
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object(object: Tagged<T>, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_tagged(object: TaggedUnion<T>, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_tagged_2(object: TaggedUnion<T, TaggedObject>, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_local_isolate(object: Tagged<T>, isolate: *mut LocalIsolate) -> Self {
        Self {
            base: HandleBase::with_object_local_isolate(object.base.base.ptr(), isolate),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_and_local_heap(object: Tagged<T>, local_heap: *mut LocalHeap) -> Self {
        Self {
            base: HandleBase::with_object_and_local_heap(object.base.base.ptr(), local_heap),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> scope::New for Handle<T> {
    #[inline(always)]
    unsafe fn new() -> Self { Handle::<T>::new() }
}

impl<S: Copy, T: Copy> v8_local_handle::New<Handle<S>, S> for Handle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<S>) -> Self { Handle::<T>::from_handle::<S>(handle) }
}

pub trait PatchValue<T>: Sized {
    unsafe fn patch_value(this: *mut Self, new_value: T);
}

#[cfg(feature = "v8")]
impl<T: Copy> PatchValue<Tagged<T>> for Handle<T> {
    #[inline(always)]
    unsafe fn patch_value(this: *mut Self, new_value: Tagged<T>) { Handle::<T>::patch_value(this, new_value) }
}

#[cfg(feature = "v8")]
impl PatchValue<TaggedObject> for Handle<Object> {
    #[inline(always)]
    unsafe fn patch_value(this: *mut Self, new_value: TaggedObject) {
        Handle::<Object>::patch_value_object(this, new_value)
    }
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
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleScope {
    pub isolate: *mut Isolate,
    pub prev_next: *mut usize,
    pub prev_limit: *mut usize,
}

#[cfg(feature = "v8")]
impl HandleScope {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    /// Limit for number of handles with --check-handle-count. This is
    /// large enough to compile natives and pass unit tests with some
    /// slack for future changes to natives.
    pub const CHECK_HANDLE_THRESHOLD: i32 = 48 * 1024;
}

#[cfg(feature = "v8")]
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
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "v8")]
pub type DirectHandleByteArrayFixedInt32Array = DirectHandle<FixedIntegerArrayBase<i32, ByteArray>>;

#[cfg(feature = "v8")]
pub type DirectHandleByteArrayFixedUInt32Array = DirectHandle<FixedIntegerArrayBase<u32, ByteArray>>;

#[cfg(feature = "v8")]
pub type DirectHandleByteArrayFixedUInt16Array = DirectHandle<FixedIntegerArrayBase<u16, ByteArray>>;

#[cfg(feature = "v8")]
pub type DirectHandleEvaluatedModule = DirectHandle<ModuleInState<Module, { ModuleStatus::Evaluated as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleEvaluatedErrorModule =
    DirectHandle<ModuleInState<Module, { ModuleStatus::EvaluatedError as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleEvaluatingModule = DirectHandle<ModuleInState<Module, { ModuleStatus::Evaluating as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleEvaluatingAsyncModule =
    DirectHandle<ModuleInState<Module, { ModuleStatus::EvaluatingAsync as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleFirst = DirectHandle<ModuleInState<Module, { ModuleStatus::Unlinked as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleLinkingModule = DirectHandle<ModuleInState<Module, { ModuleStatus::Linking as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleEvaluatedSourceTextModule =
    DirectHandle<ModuleInState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleEvaluatedErrorSourceTextModule =
    DirectHandle<ModuleInState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleEvaluatingSourceTextModule =
    DirectHandle<ModuleInState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleEvaluatingAsyncSourceTextModule =
    DirectHandle<ModuleInState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleLinkedSourceTextModule =
    DirectHandle<ModuleInState<SourceTextModule, { ModuleStatus::Linked as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleLinkingSourceTextModule =
    DirectHandle<ModuleInState<SourceTextModule, { ModuleStatus::Linking as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandlePreLinkingSourceTextModule =
    DirectHandle<ModuleInState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleEvaluatedSyntheticModule =
    DirectHandle<ModuleInState<SyntheticModule, { ModuleStatus::Evaluated as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleEvaluatedErrorSyntheticModule =
    DirectHandle<ModuleInState<SyntheticModule, { ModuleStatus::EvaluatedError as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleEvaluatingSyntheticModule =
    DirectHandle<ModuleInState<SyntheticModule, { ModuleStatus::Evaluating as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleLinkedSyntheticModule =
    DirectHandle<ModuleInState<SyntheticModule, { ModuleStatus::Linked as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandlePreLinkingSyntheticModule =
    DirectHandle<ModuleInState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>>;

#[cfg(feature = "v8")]
pub type DirectHandleFixedArrayByteArray = DirectHandle<Union<ByteArray, FixedArray>>;

#[cfg(feature = "v8")]
pub type DirectHandleNullFunctionTemplateInfo = DirectHandle<Union<FunctionTemplateInfo, Null>>;

#[cfg(feature = "v8")]
pub type DirectHandleUndefinedJSArrayBuffer = DirectHandle<Union<JSArrayBuffer, Undefined>>;

#[cfg(feature = "v8")]
pub type DirectHandleJSProxy = DirectHandle<Union<JSObject, JSProxy>>;

#[cfg(feature = "v8")]
pub type DirectHandleUndefinedJSObjectOrUndefined = DirectHandle<Union<JSObject, Undefined>>;

#[cfg(feature = "v8")]
pub type DirectHandleNullJSPrototype = DirectHandle<Union<JSReceiver, Null>>;

#[cfg(feature = "v8")]
pub type DirectHandleUndefinedJSReceiver = DirectHandle<Union<JSReceiver, Undefined>>;

#[cfg(feature = "v8")]
pub type DirectHandleNullJSTemporalZonedDateTime = DirectHandle<Union<JSTemporalZonedDateTime, Null>>;

#[cfg(feature = "v8")]
pub type DirectHandlePropertyCell = DirectHandle<Union<Map, PropertyCell>>;

#[cfg(feature = "v8")]
pub type DirectHandleScript = DirectHandle<Union<SharedFunctionInfo, Script>>;

#[cfg(feature = "v8")]
pub type DirectHandleCell = DirectHandle<Union<Smi, Cell>>;

#[cfg(feature = "v8")]
pub type DirectHandleFixedArraySmi = DirectHandle<Union<Smi, FixedArray>>;

#[cfg(feature = "v8")]
pub type DirectHandleForeign = DirectHandle<Union<Smi, Foreign>>;

#[cfg(feature = "v8")]
pub type DirectHandleHeapNumber = DirectHandle<Union<Smi, HeapNumber>>;

#[cfg(feature = "v8")]
pub type DirectHandleJSFunction = DirectHandle<Union<Smi, JSFunction>>;

#[cfg(feature = "v8")]
pub type DirectHandlePromiseReaction = DirectHandle<Union<Smi, PromiseReaction>>;

#[cfg(feature = "v8")]
pub type DirectHandleUndefinedString = DirectHandle<Union<String, Undefined>>;

#[cfg(feature = "v8")]
pub type DirectHandleAccessCheckInfo = DirectHandle<Union<Undefined, AccessCheckInfo>>;

#[cfg(feature = "v8")]
pub type DirectHandleFunctionTemplateInfo = DirectHandle<Union<Undefined, FunctionTemplateInfo>>;

#[cfg(feature = "v8")]
pub type DirectHandleInterceptorInfo = DirectHandle<Union<Undefined, InterceptorInfo>>;

#[cfg(feature = "v8")]
pub type DirectHandleObjectTemplateInfo = DirectHandle<Union<Undefined, ObjectTemplateInfo>>;

#[cfg(feature = "v8")]
pub type DirectHandleString = DirectHandle<Union<Undefined, String>>;

#[cfg(feature = "v8")]
pub type DirectHandleWasmImportData = DirectHandle<Union<WasmTrustedInstanceData, WasmImportData>>;

impl<T: Copy> DirectHandle<T> {
    #[inline(always)]
    pub unsafe fn null() -> Self { Self::from_handle(Handle::<T>::null()) }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn make(object: Tagged<T>, isolate: *mut Isolate) -> Self {
        Self::from_handle(Handle::<T>::make(object, isolate))
    }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle: Handle::<T>::new(), _of: std::marker::PhantomData } }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object(object: Tagged<T>, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<T>::with_object(object, isolate), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_tagged(object: TaggedUnion<T>, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<T>::with_object_tagged(object, isolate), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_tagged_2(object: TaggedUnion<T, TaggedObject>, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<T>::with_object_tagged_2(object, isolate), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_local_isolate<U: Copy>(object: U, isolate: *mut LocalIsolate) -> Self
    where
        Handle<T>: address_region::New<U, *mut LocalIsolate>,
    {
        Self {
            handle: <Handle<T> as address_region::New<U, *mut LocalIsolate>>::new(object, isolate),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_and_local_heap<U: Copy>(object: U, local_heap: *mut LocalHeap) -> Self
    where
        Handle<T>: address_region::New<U, *mut LocalHeap>,
    {
        Self {
            handle: <Handle<T> as address_region::New<U, *mut LocalHeap>>::new(object, local_heap),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_bigint(handle: DirectHandle<BigInt>) -> Self {
        Self { handle: Handle::<T>::from_handle::<BigInt>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_native_context(handle: DirectHandle<NativeContext>) -> Self {
        Self { handle: Handle::<T>::from_handle::<NativeContext>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_name_dictionary(handle: DirectHandle<NameDictionary>) -> Self {
        Self { handle: Handle::<T>::from_handle::<NameDictionary>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_number_dictionary(handle: DirectHandle<NumberDictionary>) -> Self {
        Self { handle: Handle::<T>::from_handle::<NumberDictionary>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_fixed_array(handle: DirectHandle<FixedArray>) -> Self {
        Self { handle: Handle::<T>::from_handle::<FixedArray>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_code(handle: DirectHandle<Code>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Code>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_interceptor_info(handle: DirectHandle<InterceptorInfo>) -> Self {
        Self { handle: Handle::<T>::from_handle::<InterceptorInfo>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_function(handle: DirectHandle<JSFunction>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSFunction>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_global_proxy(handle: DirectHandle<JSGlobalProxy>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSGlobalProxy>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_object(handle: DirectHandle<JSObject>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSObject>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_receiver(handle: DirectHandle<JSReceiver>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSReceiver>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_map(handle: DirectHandle<Map>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Map>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_name(handle: DirectHandle<Name>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Name>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_undefined_read_only(handle: DirectHandle<ReadOnly<Undefined>>) -> Self {
        Self { handle: Handle::<T>::from_handle::<ReadOnly<Undefined>>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle(handle: DirectHandle<String>) -> Self {
        Self { handle: Handle::<T>::from_handle::<String>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "builtins")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_swiss_name_dictionary(handle: DirectHandle<SwissNameDictionary>) -> Self {
        Self { handle: Handle::<T>::from_handle::<SwissNameDictionary>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_prototype(handle: DirectHandleNullJSPrototype) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<Union<JSReceiver, Null>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_array(handle: DirectHandle<WasmArray>) -> Self {
        Self { handle: Handle::<T>::from_handle::<WasmArray>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_custom_map(handle: DirectHandle<WasmCustomMap>) -> Self {
        Self { handle: Handle::<T>::from_handle::<WasmCustomMap>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_exported_function(handle: DirectHandle<WasmExportedFunction>) -> Self {
        Self { handle: Handle::<T>::from_handle::<WasmExportedFunction>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_bound_function(handle: DirectHandle<JSBoundFunction>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSBoundFunction>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array(handle: DirectHandle<JSArray>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSArray>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array_buffer_view(handle: DirectHandle<JSArrayBufferView>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSArrayBufferView>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_date_time_format(handle: DirectHandle<JSDateTimeFormat>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSDateTimeFormat>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_global_object(handle: DirectHandle<JSGlobalObject>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSGlobalObject>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_module_namespace(handle: DirectHandle<JSModuleNamespace>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSModuleNamespace>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_number_format(handle: DirectHandle<JSNumberFormat>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSNumberFormat>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_primitive_wrapper(handle: DirectHandle<JSPrimitiveWrapper>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSPrimitiveWrapper>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_typed_array(handle: DirectHandle<JSTypedArray>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSTypedArray>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_exception_package(handle: DirectHandle<WasmExceptionPackage>) -> Self {
        Self { handle: Handle::<T>::from_handle::<WasmExceptionPackage>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_tag_object(handle: DirectHandle<WasmTagObject>) -> Self {
        Self { handle: Handle::<T>::from_handle::<WasmTagObject>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array_buffer(handle: DirectHandle<JSArrayBuffer>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSArrayBuffer>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_map(handle: DirectHandle<JSMap>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSMap>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_promise(handle: DirectHandle<JSPromise>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSPromise>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_proxy(handle: DirectHandle<JSProxy>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSProxy>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_regexp(handle: DirectHandle<JSRegExp>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSRegExp>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_set(handle: DirectHandle<JSSet>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSSet>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_instant(handle: DirectHandle<JSTemporalInstant>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSTemporalInstant>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_date(handle: DirectHandle<JSTemporalPlainDate>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSTemporalPlainDate>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_month_day(
        handle: DirectHandle<JSTemporalPlainMonthDay>,
    ) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<JSTemporalPlainMonthDay>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_time(handle: DirectHandle<JSTemporalPlainTime>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSTemporalPlainTime>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_year_month(
        handle: DirectHandle<JSTemporalPlainYearMonth>,
    ) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<JSTemporalPlainYearMonth>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_callable(handle: DirectHandle<UnionJSFunctionJSBoundFunction>) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<UnionJSFunctionJSBoundFunction>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_instance_object(handle: DirectHandle<WasmInstanceObject>) -> Self {
        Self { handle: Handle::<T>::from_handle::<WasmInstanceObject>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_memory_object(handle: DirectHandle<WasmMemoryObject>) -> Self {
        Self { handle: Handle::<T>::from_handle::<WasmMemoryObject>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_in_state_direct_handle(
        handle: DirectHandleEvaluatingSourceTextModule,
    ) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<ModuleInState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>(
                handle.handle,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_internalized_string(handle: DirectHandle<InternalizedString>) -> Self {
        Self { handle: Handle::<T>::from_handle::<InternalizedString>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_symbol(handle: DirectHandle<Symbol>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Symbol>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_function_template_info(handle: DirectHandle<FunctionTemplateInfo>) -> Self {
        Self { handle: Handle::<T>::from_handle::<FunctionTemplateInfo>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_finalization_registry(handle: DirectHandle<JSFinalizationRegistry>) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<JSFinalizationRegistry>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_null(handle: DirectHandle<Null>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Null>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_script(handle: DirectHandle<Script>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Script>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_shared_function_info(handle: DirectHandle<SharedFunctionInfo>) -> Self {
        Self { handle: Handle::<T>::from_handle::<SharedFunctionInfo>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_smi(handle: DirectHandle<Smi>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Smi>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_undefined(handle: DirectHandle<Undefined>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Undefined>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_any(handle: DirectHandle<UnionHeapNumberBigInt>) -> Self {
        Self { handle: Handle::<T>::from_handle::<UnionHeapNumberBigInt>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_one_byte_string(handle: DirectHandle<SeqOneByteString>) -> Self {
        Self { handle: Handle::<T>::from_handle::<SeqOneByteString>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_two_byte_string(handle: DirectHandle<SeqTwoByteString>) -> Self {
        Self { handle: Handle::<T>::from_handle::<SeqTwoByteString>(handle.handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_direct_handle_object_template_info(handle: DirectHandle<ObjectTemplateInfo>) -> Self {
        Self { handle: Handle::<T>::from_handle::<ObjectTemplateInfo>(handle.handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle(handle: Handle<T>) -> Self { Self { handle, _of: std::marker::PhantomData } }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_read_only(handle: Handle<ReadOnly<T>>) -> Self {
        Self { handle: Handle::<T>::from_handle::<ReadOnly<T>>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_true(handle: Handle<True>) -> Self {
        Self { handle: Handle::<T>::from_handle::<True>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_number_dictionary(handle: Handle<NumberDictionary>) -> Self {
        Self { handle: Handle::<T>::from_handle::<NumberDictionary>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_byte_array(handle: Handle<ByteArray>) -> Self {
        Self { handle: Handle::<T>::from_handle::<ByteArray>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_fixed_array(handle: Handle<FixedArray>) -> Self {
        Self { handle: Handle::<T>::from_handle::<FixedArray>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_internalized_string(handle: Handle<InternalizedString>) -> Self {
        Self { handle: Handle::<T>::from_handle::<InternalizedString>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_name_dictionary(handle: Handle<NameDictionary>) -> Self {
        Self { handle: Handle::<T>::from_handle::<NameDictionary>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_null(handle: Handle<Null>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Null>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_string(handle: Handle<String>) -> Self {
        Self { handle: Handle::<T>::from_handle::<String>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_the_hole(handle: Handle<TheHole>) -> Self {
        Self { handle: Handle::<T>::from_handle::<TheHole>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_undefined(handle: Handle<Undefined>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Undefined>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_wasm_null(handle: Handle<WasmNull>) -> Self {
        Self { handle: Handle::<T>::from_handle::<WasmNull>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_js_array(handle: Handle<JSArray>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSArray>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_js_function(handle: Handle<JSFunction>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSFunction>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_js_global_object(handle: Handle<JSGlobalObject>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSGlobalObject>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_js_object(handle: Handle<JSObject>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSObject>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_js_proxy(handle: Handle<JSProxy>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSProxy>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_js_typed_array(handle: Handle<JSTypedArray>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSTypedArray>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_module(handle: HandleEvaluatedModule) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<ModuleInState<Module, { ModuleStatus::Evaluated as i32 }>>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_module_2(handle: HandleEvaluatedErrorModule) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<ModuleInState<Module, { ModuleStatus::EvaluatedError as i32 }>>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_module_3(handle: HandleLinkedModule) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<ModuleInState<Module, { ModuleStatus::Linked as i32 }>>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_module_5(handle: HandleLinkingModule) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<ModuleInState<Module, { ModuleStatus::Linking as i32 }>>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_module_6(handle: HandlePreLinkingModule) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<ModuleInState<Module, { ModuleStatus::PreLinking as i32 }>>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_source_text_module_in_state_handle(
        handle: HandleEvaluatingSourceTextModule,
    ) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<ModuleInState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>(
                handle,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_source_text_module_in_state_handle_2(
        handle: HandleEvaluatingAsyncSourceTextModule,
    ) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<ModuleInState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>(
                handle,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_source_text_module_in_state_handle_3(
        handle: HandleEvaluatedSourceTextModule,
    ) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<ModuleInState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>(
                handle,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_symbol(handle: Handle<Symbol>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Symbol>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_bigint(handle: Handle<BigInt>) -> Self {
        Self { handle: Handle::<T>::from_handle::<BigInt>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_code(handle: Handle<Code>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Code>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_foreign(handle: Handle<Foreign>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Foreign>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_heap_number(handle: Handle<HeapNumber>) -> Self {
        Self { handle: Handle::<T>::from_handle::<HeapNumber>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_js_array_buffer(handle: Handle<JSArrayBuffer>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSArrayBuffer>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_js_receiver(handle: Handle<JSReceiver>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSReceiver>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_property_cell(handle: Handle<PropertyCell>) -> Self {
        Self { handle: Handle::<T>::from_handle::<PropertyCell>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_script(handle: Handle<Script>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Script>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_smi(handle: Handle<Smi>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Smi>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_js_any(handle: Handle<UnionHeapNumberBigInt>) -> Self {
        Self { handle: Handle::<T>::from_handle::<UnionHeapNumberBigInt>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_number(handle: HandleHeapNumber) -> Self {
        Self { handle: Handle::<T>::from_handle::<Union<Smi, HeapNumber>>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_undefined_union(handle: HandleFixedArrayUndefined) -> Self {
        Self { handle: Handle::<T>::from_handle::<Union<Undefined, FixedArray>>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_slot(slot: *mut usize) -> Self { Self::from_handle(Handle::<T>::with_location(slot)) }

    #[inline(always)]
    pub unsafe fn arrow(self) -> Handle<T> { self.handle }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn deref(self) -> Tagged<T> { self.handle.deref() }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn deref_2(self) -> TaggedUnion<T> { self.handle.deref_2() }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn deref_3(self) -> TaggedUnion<T, TaggedObject> { self.handle.deref_3() }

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

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn is_identical_to<S: Copy>(self, other: Handle<S>) -> bool {
        self.handle.base.is_identical_to_handle_base(other.base)
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn is_identical_to_direct_handle<S: Copy>(self, other: DirectHandle<S>) -> bool {
        self.handle.base.is_identical_to_handle_base(other.handle.base)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_do_not_check(do_not_check: no_checking_tag) -> Self {
        _ = StackAllocated::new(do_not_check);
        Self { handle: Handle::<T>::new(), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_other(other: Self, do_not_check: no_checking_tag) -> Self {
        _ = StackAllocated::new(do_not_check);
        Self { handle: other.handle, _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<const N: i32, const M: i32> DirectHandle<ModuleInState_2<SourceTextModule, N, M>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_in_state_direct_handle_2(
        handle: DirectHandleEvaluatingAsyncSourceTextModule,
    ) -> Self {
        Self {
            handle: Handle::<ModuleInState_2<SourceTextModule, N, M>>::from_handle::<
                ModuleInState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
            >(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: i32> DirectHandle<ModuleInStateLinkedModule<N>> {
    #[inline(always)]
    pub unsafe fn from_handle_module_4(handle: HandleEvaluatingAsyncModule) -> Self {
        Self {
            handle: Handle::<ModuleInStateLinkedModule<N>>::from_handle::<
                ModuleInState<Module, { ModuleStatus::EvaluatingAsync as i32 }>,
            >(handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> scope::New for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new() -> Self { DirectHandle::<T>::new() }
}

#[cfg(feature = "v8")]
pub trait New<T>: Sized {
    unsafe fn new(object: T, isolate: *mut Isolate) -> Self;
}

#[cfg(feature = "v8")]
impl<T: Copy> New<Tagged<T>> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, isolate: *mut Isolate) -> Self { DirectHandle::<T>::with_object(object, isolate) }
}

#[cfg(feature = "v8")]
impl New<Tagged<FieldType, TaggedObject>> for DirectHandle<FieldType> {
    #[inline(always)]
    unsafe fn new(object: Tagged<FieldType, TaggedObject>, isolate: *mut Isolate) -> Self {
        DirectHandle::<FieldType>::with_object_field_type(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl New<TaggedHeapObject> for DirectHandle<HeapObject> {
    #[inline(always)]
    unsafe fn new(object: TaggedHeapObject, isolate: *mut Isolate) -> Self {
        DirectHandle::<HeapObject>::with_object_heap_object(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl New<TaggedObject> for DirectHandle<Object> {
    #[inline(always)]
    unsafe fn new(object: TaggedObject, isolate: *mut Isolate) -> Self {
        DirectHandle::<Object>::with_object_object(object, isolate)
    }
}

#[cfg(feature = "unittests")]
impl New<TaggedFixedArrayReadOnly> for DirectHandle<ReadOnly<FixedArray>> {
    #[inline(always)]
    unsafe fn new(object: TaggedFixedArrayReadOnly, isolate: *mut Isolate) -> Self {
        DirectHandle::<ReadOnly<FixedArray>>::with_object_fixed_array(object, isolate)
    }
}

#[cfg(feature = "unittests")]
impl New<TaggedInternalizedString> for DirectHandle<ReadOnly<InternalizedString>> {
    #[inline(always)]
    unsafe fn new(object: TaggedInternalizedString, isolate: *mut Isolate) -> Self {
        DirectHandle::<ReadOnly<InternalizedString>>::with_object_internalized_string(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl New<TaggedNullReadOnly> for DirectHandle<ReadOnly<Null>> {
    #[inline(always)]
    unsafe fn new(object: TaggedNullReadOnly, isolate: *mut Isolate) -> Self {
        DirectHandle::<ReadOnly<Null>>::with_object_null(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl New<TaggedUndefinedReadOnly> for DirectHandle<ReadOnly<Undefined>> {
    #[inline(always)]
    unsafe fn new(object: TaggedUndefinedReadOnly, isolate: *mut Isolate) -> Self {
        DirectHandle::<ReadOnly<Undefined>>::with_object_undefined(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl New<TaggedSmi> for DirectHandle<Smi> {
    #[inline(always)]
    unsafe fn new(object: TaggedSmi, isolate: *mut Isolate) -> Self {
        DirectHandle::<Smi>::with_object_smi(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> New<TaggedUnion<T>> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T>, isolate: *mut Isolate) -> Self {
        DirectHandle::<T>::with_object_tagged(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> New<TaggedUnion<T, TaggedObject>> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T, TaggedObject>, isolate: *mut Isolate) -> Self {
        DirectHandle::<T>::with_object_tagged_2(object, isolate)
    }
}

pub trait New_4<S>: Sized {
    unsafe fn new(handle: DirectHandle<S>) -> Self;
}

#[cfg(feature = "v8")]
pub trait New_3: Sized {
    unsafe fn new(handle: DirectHandle<InternalizedString>) -> Self;
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<BigInt>, BigInt> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<BigInt>) -> Self { DirectHandle::<T>::from_direct_handle_bigint(handle) }
}

#[cfg(feature = "v8")]
impl v8_local_handle::New<DirectHandle<GlobalDictionary>, GlobalDictionary> for DirectHandle<FixedArray> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<GlobalDictionary>) -> Self {
        DirectHandle::<FixedArray>::from_direct_handle_global_dictionary(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<NameDictionary>, NameDictionary> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<NameDictionary>) -> Self {
        DirectHandle::<T>::from_direct_handle_name_dictionary(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<NumberDictionary>, NumberDictionary> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<NumberDictionary>) -> Self {
        DirectHandle::<T>::from_direct_handle_number_dictionary(handle)
    }
}

#[cfg(feature = "v8")]
impl v8_local_handle::New<DirectHandle<SimpleNameDictionary>, SimpleNameDictionary> for DirectHandle<FixedArray> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<SimpleNameDictionary>) -> Self {
        DirectHandle::<FixedArray>::from_direct_handle_simple_name_dictionary(handle)
    }
}

#[cfg(feature = "v8")]
impl v8_local_handle::New<DirectHandle<SimpleNumberDictionary>, SimpleNumberDictionary> for DirectHandle<FixedArray> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<SimpleNumberDictionary>) -> Self {
        DirectHandle::<FixedArray>::from_direct_handle_simple_number_dictionary(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<JSFunction>, JSFunction> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSFunction>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_function(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<JSObject>, JSObject> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSObject>) -> Self { DirectHandle::<T>::from_direct_handle_js_object(handle) }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<JSReceiver>, JSReceiver> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSReceiver>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_receiver(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<Name>, Name> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Name>) -> Self { DirectHandle::<T>::from_direct_handle_name(handle) }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<String>, String> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<String>) -> Self { DirectHandle::<T>::from_direct_handle(handle) }
}

#[cfg(feature = "builtins")]
impl<T: Copy> v8_local_handle::New<DirectHandle<SwissNameDictionary>, SwissNameDictionary> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<SwissNameDictionary>) -> Self {
        DirectHandle::<T>::from_direct_handle_swiss_name_dictionary(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandleNullJSPrototype, Union<JSReceiver, Null>> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandleNullJSPrototype) -> Self {
        DirectHandle::<T>::from_direct_handle_js_prototype(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_4<JSDateTimeFormat> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSDateTimeFormat>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_date_time_format(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<JSModuleNamespace>, JSModuleNamespace> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSModuleNamespace>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_module_namespace(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_4<JSNumberFormat> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSNumberFormat>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_number_format(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<JSTypedArray>, JSTypedArray> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSTypedArray>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_typed_array(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<JSArrayBuffer>, JSArrayBuffer> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSArrayBuffer>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_array_buffer(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<JSPromise>, JSPromise> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSPromise>) -> Self { DirectHandle::<T>::from_direct_handle_js_promise(handle) }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<JSTemporalPlainDate>, JSTemporalPlainDate> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSTemporalPlainDate>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_temporal_plain_date(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<JSTemporalPlainMonthDay>, JSTemporalPlainMonthDay> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSTemporalPlainMonthDay>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_temporal_plain_month_day(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<JSTemporalPlainTime>, JSTemporalPlainTime> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSTemporalPlainTime>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_temporal_plain_time(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<JSTemporalPlainYearMonth>, JSTemporalPlainYearMonth>
    for DirectHandle<T>
{
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSTemporalPlainYearMonth>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_temporal_plain_year_month(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_3 for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<InternalizedString>) -> Self {
        DirectHandle::<T>::from_direct_handle_internalized_string(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<Symbol>, Symbol> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Symbol>) -> Self { DirectHandle::<T>::from_direct_handle_symbol(handle) }
}

#[cfg(feature = "unittests")]
impl v8_local_handle::New<DirectHandle<Boolean>, Boolean> for DirectHandle<Object> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Boolean>) -> Self { DirectHandle::<Object>::from_direct_handle_boolean(handle) }
}

#[cfg(feature = "unittests")]
impl v8_local_handle::New<DirectHandle<HeapNumber>, HeapNumber> for DirectHandle<Object> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<HeapNumber>) -> Self {
        DirectHandle::<Object>::from_direct_handle_heap_number(handle)
    }
}

#[cfg(feature = "v8")]
impl v8_local_handle::New<DirectHandle<HeapObject>, HeapObject> for DirectHandle<Object> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<HeapObject>) -> Self {
        DirectHandle::<Object>::from_direct_handle_heap_object(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<Null>, Null> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Null>) -> Self { DirectHandle::<T>::from_direct_handle_null(handle) }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<Smi>, Smi> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Smi>) -> Self { DirectHandle::<T>::from_direct_handle_smi(handle) }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<Undefined>, Undefined> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Undefined>) -> Self { DirectHandle::<T>::from_direct_handle_undefined(handle) }
}

#[cfg(feature = "v8")]
impl v8_local_handle::New<DirectHandle<UnionHeapNumberFunctionTemplateInfo>, UnionHeapNumberFunctionTemplateInfo>
    for DirectHandle<Object>
{
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<UnionHeapNumberFunctionTemplateInfo>) -> Self {
        DirectHandle::<Object>::from_direct_handle_smi_union_2(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<UnionHeapNumberBigInt>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_any(handle)
    }
}

#[cfg(feature = "v8")]
impl v8_local_handle::New<DirectHandleHeapNumber, Union<Smi, HeapNumber>> for DirectHandle<Object> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandleHeapNumber) -> Self { DirectHandle::<Object>::from_direct_handle_number(handle) }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<SeqOneByteString>, SeqOneByteString> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<SeqOneByteString>) -> Self {
        DirectHandle::<T>::from_direct_handle_seq_one_byte_string(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<DirectHandle<SeqTwoByteString>, SeqTwoByteString> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<SeqTwoByteString>) -> Self {
        DirectHandle::<T>::from_direct_handle_seq_two_byte_string(handle)
    }
}

#[cfg(feature = "unittests")]
impl v8_local_handle::New<DirectHandle<ExternalString>, ExternalString> for DirectHandle<String> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<ExternalString>) -> Self {
        DirectHandle::<String>::from_direct_handle_external_string(handle)
    }
}

impl<T: Copy> v8_local_handle::New<Handle<T>, T> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<T>) -> Self { DirectHandle::<T>::from_handle(handle) }
}

#[inline(always)]
pub unsafe fn indirect_handle<T: Copy>(handle: DirectHandle<T>) -> Handle<T> { handle.handle }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn indirect_handle_with_isolate<T: Copy>(handle: DirectHandle<T>, isolate: *mut Isolate) -> Handle<T> {
    handle.handle
}

pub trait IndirectHandle<T, T_2>: Sized {
    unsafe fn indirect_handle(handle: Self, isolate: *mut T) -> Handle<T_2>;
}

#[cfg(feature = "v8")]
impl<T: Copy> IndirectHandle<Isolate, T> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn indirect_handle(handle: Self, isolate: *mut Isolate) -> Handle<T> {
        indirect_handle_with_isolate::<T>(handle, isolate)
    }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn indirect_handle_with_isolate_local_isolate<T: Copy>(
    handle: DirectHandle<T>,
    isolate: *mut LocalIsolate,
) -> Handle<T> {
    handle.handle
}

#[cfg(feature = "v8")]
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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> DirectHandleUnchecked<T> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: DirectHandle::<T>::with_do_not_check(StackAllocated::DO_NOT_CHECK), _of: std::marker::PhantomData }
    }

    /// Implicit conversion from handles.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_direct_handle(other: DirectHandle<T>) -> Self {
        Self { base: DirectHandle::<T>::with_other(other, StackAllocated::DO_NOT_CHECK), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> scope::New for DirectHandleUnchecked<T> {
    #[inline(always)]
    unsafe fn new() -> Self { DirectHandleUnchecked::<T>::new() }
}

pub trait New_2<T>: Sized {
    unsafe fn new(other: T) -> Self;
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<DirectHandle<T>> for DirectHandleUnchecked<T> {
    #[inline(always)]
    unsafe fn new(other: DirectHandle<T>) -> Self { DirectHandleUnchecked::<T>::from_direct_handle(other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVector<T> {
    pub backing: vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> DirectHandleVector<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::destroy(&raw mut (*this).backing);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        VectorConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
    {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::construct_copy(
            &raw mut (*this).backing,
            &raw const (*p1).backing,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            backing: vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_local_isolate(isolate: *mut LocalIsolate) -> Self {
        Self {
            backing: vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, n: usize)
    where
        VectorConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
    {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::construct(&raw mut (*this).backing, n);
    }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>> {
        WrappedIterator::<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>>::new(vector::<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
        >::begin(
            &raw mut (*this).backing
        ))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>> {
        WrappedIterator::<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>>::new(vector::<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
        >::end(
            &raw mut (*this).backing
        ))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::size(&raw const (*this).backing)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize)
    where
        __split_buffer<DirectHandleUnchecked<T>>: rt::Destroy,
    {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::reserve(&raw mut (*this).backing, n);
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, n: usize) -> *mut DirectHandle<T> {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::index(&raw mut (*this).backing, n)
            as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandle<T> {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::data(&raw mut (*this).backing)
            as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const DirectHandle<T> {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::data_const(&raw const (*this).backing)
            as *const DirectHandle<T>
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: DirectHandle<T>)
    where
        __split_buffer<DirectHandleUnchecked<T>>: rt::Destroy,
    {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::push_back_move_move(
            &raw mut (*this).backing,
            DirectHandleUnchecked::<T>::from_direct_handle(x),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back<U: Copy>(this: *mut Self, args: U, args_2: *mut Isolate)
    where
        __split_buffer<DirectHandleUnchecked<T>>: rt::Destroy,
        DirectHandle<T>: New<U>,
    {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::push_back_move_move(
            &raw mut (*this).backing,
            DirectHandleUnchecked::<T>::from_direct_handle(<DirectHandle<T> as New<U>>::new(args, args_2)),
        );
    }

    #[cfg(feature = "v8")]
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
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::resize(&raw mut (*this).backing, n);
    }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DirectHandleVector::<T>::destroy(this) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<*mut DirectHandleVector<AccessorPair>, false, (), (), (), false>
    for DirectHandleVector<AccessorPair>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { DirectHandleVector::<AccessorPair>::new_move(p1) }
}

#[cfg(feature = "v8")]
impl AssignMove<*mut DirectHandleVector<AccessorPair>, (), ()> for DirectHandleVector<AccessorPair> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        DirectHandleVector::<AccessorPair>::assign_move(this, p1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ConstructCopy<*const DirectHandleVector<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for DirectHandleVector<T>
where
    VectorConstructTransaction<
        DirectHandleUnchecked<T>,
        allocator<DirectHandleUnchecked<T>>,
        vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { DirectHandleVector::<T>::construct_copy(this, p1) }
}

impl<T: Copy> rt::Destroy for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleVector<T>) { DirectHandleVector::<T>::destroy(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<*mut Isolate, Isolate> for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate) -> Self { DirectHandleVector::<T>::new(isolate) }
}

#[cfg(feature = "v8")]
impl<T: Copy> v8_local_handle::New<*mut LocalIsolate, LocalIsolate> for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn new(isolate: *mut LocalIsolate) -> Self { DirectHandleVector::<T>::from_local_isolate(isolate) }
}

impl<T: Copy> Size for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { DirectHandleVector::<T>::size(this) }
}

impl<T: Copy> Data<*mut DirectHandleVector<T>, *mut DirectHandle<T>> for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut DirectHandle<T> { DirectHandleVector::<T>::data(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleSmallVector<T, const SIZE: usize> {
    pub backing: SmallVector<DirectHandleUnchecked<T>, SIZE>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, const SIZE: usize> DirectHandleSmallVector<T, SIZE> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<DirectHandleUnchecked<T>, SIZE>>::destroy(&raw mut (*this).backing);
    }

    #[inline]
    pub unsafe fn construct<IsolateT: Copy>(this: *mut Self, isolate: *mut IsolateT)
    where
        SmallVector<DirectHandleUnchecked<T>, SIZE>: Construct_2,
    {
        (*this).backing = rt::zeroed::<SmallVector<DirectHandleUnchecked<T>, SIZE>>();
        <SmallVector<DirectHandleUnchecked<T>, SIZE> as Construct_2>::construct(&raw mut (*this).backing);
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandle<T> {
        <SmallVector<DirectHandleUnchecked<T>, SIZE>>::data(&raw mut (*this).backing) as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator<*mut DirectHandleUnchecked<T>, DirectHandle<T>> {
        WrappedIterator::<*mut DirectHandleUnchecked<T>, DirectHandle<T>>::new(<SmallVector<
            DirectHandleUnchecked<T>,
            SIZE,
        >>::begin(
            &raw mut (*this).backing
        ))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator<*mut DirectHandleUnchecked<T>, DirectHandle<T>> {
        WrappedIterator::<*mut DirectHandleUnchecked<T>, DirectHandle<T>>::new(<SmallVector<
            DirectHandleUnchecked<T>,
            SIZE,
        >>::end(&raw mut (*this).backing))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        <SmallVector<DirectHandleUnchecked<T>, SIZE>>::size(&raw const (*this).backing)
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, n: usize) -> *mut DirectHandle<T> {
        <SmallVector<DirectHandleUnchecked<T>, SIZE>>::index(&raw mut (*this).backing, n) as *mut DirectHandle<T>
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: DirectHandle<T>) {
        <SmallVector<DirectHandleUnchecked<T>, SIZE>>::push_back(
            &raw mut (*this).backing,
            DirectHandleUnchecked::<T>::from_direct_handle(x),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize) {
        <SmallVector<DirectHandleUnchecked<T>, SIZE>>::reserve(&raw mut (*this).backing, n);
    }
}

impl<T: Copy> DirectHandleSmallVector<T, 4> {
    #[inline]
    pub unsafe fn index_const(this: *const Self, n: usize) -> *const DirectHandle<T> {
        <SmallVector<DirectHandleUnchecked<T>, 4>>::index_const(&raw const (*this).backing, n) as *const DirectHandle<T>
    }
}

impl<T: Copy> DirectHandleSmallVector<T, 8> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back<Args0: Copy>(this: *mut Self, args: *mut DirectHandle<T>) {
        <SmallVector<DirectHandleUnchecked<T>, 8>>::emplace_back_4::<DirectHandle<T>, Args0>(
            &raw mut (*this).backing,
            args,
        );
    }
}

impl<T: Copy, const SIZE: usize> rt::Destroy for DirectHandleSmallVector<T, SIZE> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleSmallVector<T, SIZE>) { DirectHandleSmallVector::<T, SIZE>::destroy(this) }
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
pub unsafe fn direct_handle<T: Copy>(handle: Handle<T>) -> DirectHandle<T> { DirectHandle::<T>::from_handle(handle) }

impl HandleBase {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object(object: usize, isolate: *mut Isolate) -> Self {
        Self { location: HandleScope::create_handle(isolate, object) }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_local_isolate(object: usize, isolate: *mut LocalIsolate) -> Self {
        Self { location: LocalHandleScope::get_handle(LocalIsolate::heap(isolate), object) }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_and_local_heap(object: usize, local_heap: *mut LocalHeap) -> Self {
        Self { location: LocalHandleScope::get_handle(local_heap, object) }
    }

    /// Check if this handle refers to the exact same object as the other handle.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn is_identical_to_handle_base(self, that: Self) -> bool {
        if self.location == that.location {
            return true;
        }
        if self.location.is_null() || that.location.is_null() {
            return false;
        }
        TaggedObject::with_o(*self.location).base.eq(TaggedObject::with_o(*that.location).base)
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_heap_object<T: Copy, U: Copy>(value: Handle<HeapObject>) -> bool
where
    U: AllowFrom<TaggedHeapObject, ()>,
{
    casting::is::<TaggedHeapObject, CastTraitsImpl<T>, HeapObject, U, (), false, (), U, (), false, (), (), (), ()>(
        value.deref_heap_object(),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is<U: Copy, T: Copy, V: Copy>(value: Handle<U>) -> bool
where
    V: AllowFrom<TaggedHeapObject, ()>,
{
    is_2::<U, TaggedHeapObject, T, V, ()>(value.deref())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_object<T: Copy>(value: Handle<Object>) -> bool
where
    TaggedObject: Is<T, Object, (), (), (), (), (), (), false>,
{
    <TaggedObject as Is<T, Object, (), (), (), (), (), (), false>>::is(value.deref_object())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_js_any<T: Copy, U: Copy>(value: Handle<UnionHeapNumberBigInt>) -> bool
where
    U: AllowFrom<TaggedObject, ()>,
{
    is_union_tagged::<UnionHeapNumberBigInt, TaggedObject, T, U, ()>(value.deref_3())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_in_state<U: Copy, T: Copy>(value: Handle<U>) -> bool
where
    CastTraitsInState<T>: module::AllowFrom<U>,
{
    casting::is_in_state::<U, T>(value.deref())
}

#[inline]
pub unsafe fn unchecked_cast<From: Copy, To: Copy>(value: Handle<From>) -> Handle<To> {
    Handle::<To>::with_location(value.base.location())
}

pub trait UncheckedCast<T, To, From>: Sized {
    unsafe fn unchecked_cast(value: Self) -> T;
}

impl<To: Copy, From: Copy> UncheckedCast<Handle<To>, To, From> for Handle<From> {
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> Handle<To> { unchecked_cast::<From, To>(value) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Handle<ReadOnly<T>> {
    #[inline(always)]
    pub unsafe fn with_object_read_only_tagged(
        object: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
        isolate: *mut Isolate,
    ) -> Self {
        Self { base: HandleBase::with_object(object.base.base.base.ptr(), isolate), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> address_region::New<Tagged<T>, *mut Isolate> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, isolate: *mut Isolate) -> Self { Handle::<T>::with_object(object, isolate) }
}

#[cfg(feature = "v8")]
impl address_region::New<TaggedHeapObject, *mut Isolate> for Handle<HeapObject> {
    #[inline(always)]
    unsafe fn new(object: TaggedHeapObject, isolate: *mut Isolate) -> Self {
        Handle::<HeapObject>::with_object_heap_object(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl address_region::New<TaggedObject, *mut Isolate> for Handle<Object> {
    #[inline(always)]
    unsafe fn new(object: TaggedObject, isolate: *mut Isolate) -> Self {
        Handle::<Object>::with_object_object(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> address_region::New<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, *mut Isolate> for Handle<ReadOnly<T>> {
    #[inline(always)]
    unsafe fn new(object: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, isolate: *mut Isolate) -> Self {
        Handle::<ReadOnly<T>>::with_object_read_only_tagged(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl address_region::New<TaggedSmi, *mut Isolate> for Handle<Smi> {
    #[inline(always)]
    unsafe fn new(object: TaggedSmi, isolate: *mut Isolate) -> Self { Handle::<Smi>::with_object_smi(object, isolate) }
}

#[cfg(feature = "v8")]
impl<T: Copy> address_region::New<TaggedUnion<T>, *mut Isolate> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T>, isolate: *mut Isolate) -> Self {
        Handle::<T>::with_object_tagged(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> address_region::New<TaggedUnion<T, TaggedObject>, *mut Isolate> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T, TaggedObject>, isolate: *mut Isolate) -> Self {
        Handle::<T>::with_object_tagged_2(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> address_region::New<Tagged<T>, *mut LocalIsolate> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, isolate: *mut LocalIsolate) -> Self {
        Handle::<T>::with_object_local_isolate(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl address_region::New<TaggedHeapObject, *mut LocalIsolate> for Handle<HeapObject> {
    #[inline(always)]
    unsafe fn new(object: TaggedHeapObject, isolate: *mut LocalIsolate) -> Self {
        Handle::<HeapObject>::with_object_local_isolate_heap_object(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl address_region::New<TaggedObject, *mut LocalIsolate> for Handle<Object> {
    #[inline(always)]
    unsafe fn new(object: TaggedObject, isolate: *mut LocalIsolate) -> Self {
        Handle::<Object>::with_object_local_isolate_object(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl address_region::New<TaggedUndefinedReadOnly, *mut LocalIsolate> for Handle<ReadOnly<Undefined>> {
    #[inline(always)]
    unsafe fn new(object: TaggedUndefinedReadOnly, isolate: *mut LocalIsolate) -> Self {
        Handle::<ReadOnly<Undefined>>::with_object_local_isolate_undefined(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl address_region::New<TaggedSmi, *mut LocalIsolate> for Handle<Smi> {
    #[inline(always)]
    unsafe fn new(object: TaggedSmi, isolate: *mut LocalIsolate) -> Self {
        Handle::<Smi>::with_object_local_isolate_smi(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> address_region::New<Tagged<T>, *mut LocalHeap> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, local_heap: *mut LocalHeap) -> Self {
        Handle::<T>::with_object_and_local_heap(object, local_heap)
    }
}

#[cfg(feature = "v8")]
impl address_region::New<TaggedHeapObject, *mut LocalHeap> for Handle<HeapObject> {
    #[inline(always)]
    unsafe fn new(object: TaggedHeapObject, local_heap: *mut LocalHeap) -> Self {
        Handle::<HeapObject>::with_object_and_local_heap_heap_object(object, local_heap)
    }
}

#[cfg(feature = "v8")]
impl address_region::New<TaggedObject, *mut LocalHeap> for Handle<Object> {
    #[inline(always)]
    unsafe fn new(object: TaggedObject, local_heap: *mut LocalHeap) -> Self {
        Handle::<Object>::with_object_and_local_heap_object(object, local_heap)
    }
}

#[cfg(feature = "unittests")]
impl address_region::New<TaggedSmi, *mut LocalHeap> for Handle<Smi> {
    #[inline(always)]
    unsafe fn new(object: TaggedSmi, local_heap: *mut LocalHeap) -> Self {
        Handle::<Smi>::with_object_and_local_heap_smi(object, local_heap)
    }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn handle<T: Copy, T_2: Copy>(object: T, isolate: *mut Isolate) -> Handle<T_2>
where
    Handle<T_2>: address_region::New<T, *mut Isolate>,
{
    <Handle<T_2> as address_region::New<T, *mut Isolate>>::new(object, isolate)
}

pub trait Handle_2<T, T_2>: Sized {
    unsafe fn handle(object: Self, isolate: *mut T) -> Handle<T_2>;
}

#[cfg(feature = "v8")]
impl<T_2: Copy, T: Copy> Handle_2<Isolate, T_2> for T
where
    Handle<T_2>: address_region::New<Self, *mut Isolate>,
{
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: *mut Isolate) -> Handle<T_2> { handle::<T, T_2>(object, isolate) }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn handle_local_isolate<T: Copy, T_2: Copy>(object: T, isolate: *mut LocalIsolate) -> Handle<T_2>
where
    Handle<T_2>: address_region::New<T, *mut LocalIsolate>,
{
    <Handle<T_2> as address_region::New<T, *mut LocalIsolate>>::new(object, isolate)
}

#[cfg(feature = "v8")]
impl<T_2: Copy, T: Copy> Handle_2<LocalIsolate, T_2> for T
where
    Handle<T_2>: address_region::New<Self, *mut LocalIsolate>,
{
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: *mut LocalIsolate) -> Handle<T_2> {
        handle_local_isolate::<T, T_2>(object, isolate)
    }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn handle_local_heap<T: Copy, T_2: Copy>(object: T, local_heap: *mut LocalHeap) -> Handle<T_2>
where
    Handle<T_2>: address_region::New<T, *mut LocalHeap>,
{
    <Handle<T_2> as address_region::New<T, *mut LocalHeap>>::new(object, local_heap)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn handle_ptr<T: Copy>(object: *const T, isolate: *mut Isolate) -> Handle<T> {
    handle::<Tagged<T>, T>(<Tagged<T>>::from_ptr(object), isolate)
}

pub trait Handle_3<T, T_2>: Sized {
    unsafe fn handle(object: Self, isolate: *mut T) -> Handle<T_2>;
}

#[cfg(feature = "v8")]
impl<T: Copy> Handle_3<Isolate, T> for *const T {
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: *mut Isolate) -> Handle<T> { handle_ptr::<T>(object, isolate) }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn handle_ptr_local_isolate<T: Copy>(object: *const T, isolate: *mut LocalIsolate) -> Handle<T> {
    handle_local_isolate::<Tagged<T>, T>(<Tagged<T>>::from_ptr(object), isolate)
}

#[cfg(feature = "v8")]
impl<T: Copy> Handle_3<LocalIsolate, T> for *const T {
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: *mut LocalIsolate) -> Handle<T> {
        handle_ptr_local_isolate::<T>(object, isolate)
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn print_code<T: Copy>(os: *mut basic_ostream, handle: Handle<T>) -> *mut basic_ostream {
    print_brief(os, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(handle.deref().base.base))
}

pub trait PrintArrayType<T, T_2>: Sized {
    unsafe fn print_array_type(os: *mut basic_ostream, t: T) -> *mut basic_ostream;
}

#[cfg(feature = "v8")]
impl PrintArrayType<Handle<Code>, Code> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, handle: Handle<Code>) -> Self { print_code::<Code>(os, handle) }
}

#[cfg(feature = "v8")]
impl PrintArrayType<Handle<FeedbackCell>, FeedbackCell> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, handle: Handle<FeedbackCell>) -> Self {
        print_code::<FeedbackCell>(os, handle)
    }
}

#[cfg(feature = "v8")]
impl PrintArrayType<Handle<FunctionTemplateInfo>, FunctionTemplateInfo> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, handle: Handle<FunctionTemplateInfo>) -> Self {
        print_code::<FunctionTemplateInfo>(os, handle)
    }
}

#[cfg(feature = "v8")]
impl PrintArrayType<Handle<JSObject>, JSObject> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, handle: Handle<JSObject>) -> Self { print_code::<JSObject>(os, handle) }
}

#[cfg(feature = "v8")]
impl PrintArrayType<Handle<Map>, Map> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, handle: Handle<Map>) -> Self { print_code::<Map>(os, handle) }
}

#[cfg(feature = "v8")]
impl PrintArrayType<Handle<Name>, Name> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, handle: Handle<Name>) -> Self { print_code::<Name>(os, handle) }
}

#[cfg(feature = "v8")]
impl PrintArrayType<Handle<SharedFunctionInfo>, SharedFunctionInfo> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, handle: Handle<SharedFunctionInfo>) -> Self {
        print_code::<SharedFunctionInfo>(os, handle)
    }
}

#[cfg(feature = "v8")]
impl PrintArrayType<Handle<HeapObject>, HeapObject> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, handle: Handle<HeapObject>) -> Self { print_heap_object(os, handle) }
}

#[cfg(feature = "v8")]
impl PrintArrayType<Handle<UnionPropertyCell>, UnionPropertyCell> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, handle: Handle<UnionPropertyCell>) -> Self { print_map(os, handle) }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_direct_handle_object<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(value: DirectHandle<Object>) -> bool
where
    TaggedObject: Is<T, Object, U, V, (), W, X, (), false>,
{
    <TaggedObject as Is<T, Object, U, V, (), W, X, (), false>>::is(value.deref_object())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_direct_handle_heap_object<T: Copy, U: Copy>(value: DirectHandle<HeapObject>) -> bool
where
    U: AllowFrom<TaggedHeapObject, ()>,
{
    casting::is::<TaggedHeapObject, CastTraitsImpl<T>, HeapObject, U, (), false, (), U, (), false, (), (), (), ()>(
        value.deref_heap_object(),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_direct_handle_union<U: Copy, T: Copy, V: Copy>(value: DirectHandle<U>) -> bool
where
    V: AllowFrom<TaggedHeapObject, ()>,
{
    is_union_tagged::<U, TaggedHeapObject, T, V, ()>(value.deref_2())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_direct_handle<U: Copy, T: Copy, V: Copy>(value: DirectHandle<U>) -> bool
where
    V: AllowFrom<TaggedHeapObject, ()>,
{
    is_2::<U, TaggedHeapObject, T, V, ()>(value.deref())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_direct_handle_in_state<U: Copy>(value: DirectHandle<U>) -> bool
where
    CastTraitsInState<ModuleInStateLinkingSourceTextModule>: module::AllowFrom<U>,
{
    casting::is_in_state::<U, ModuleInStateLinkingSourceTextModule>(value.deref())
}

#[inline]
pub unsafe fn unchecked_cast_direct_handle<From: Copy, To: Copy>(value: DirectHandle<From>) -> DirectHandle<To> {
    DirectHandle::<To>::from_handle(unchecked_cast::<From, To>(value.handle))
}

impl<To: Copy, From: Copy> UncheckedCast<DirectHandle<To>, To, From> for DirectHandle<From> {
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> DirectHandle<To> { unchecked_cast_direct_handle::<From, To>(value) }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn print_property_cell<T: Copy>(os: *mut basic_ostream, handle: DirectHandle<T>) -> *mut basic_ostream {
    print_brief(os, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(handle.deref().base.base))
}

#[cfg(feature = "v8")]
impl<T: Copy> PrintArrayType<DirectHandle<T>, T> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, handle: DirectHandle<T>) -> Self { print_property_cell::<T>(os, handle) }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn direct_handle_tagged<T: Copy, T_2: Copy>(object: T, isolate: *mut Isolate) -> DirectHandle<T_2>
where
    DirectHandle<T_2>: New<T>,
{
    <DirectHandle<T_2> as New<T>>::new(object, isolate)
}

pub trait DirectHandle_2<T, T_2>: Sized {
    unsafe fn direct_handle(object: Self, isolate: *mut T) -> DirectHandle<T_2>;
}

#[cfg(feature = "v8")]
impl<T_2: Copy, T: Copy> DirectHandle_2<Isolate, T_2> for T
where
    DirectHandle<T_2>: New<Self>,
{
    #[inline(always)]
    unsafe fn direct_handle(object: Self, isolate: *mut Isolate) -> DirectHandle<T_2> {
        direct_handle_tagged::<T, T_2>(object, isolate)
    }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn direct_handle_tagged_local_isolate<T: Copy, T_2: Copy>(
    object: T,
    isolate: *mut LocalIsolate,
) -> DirectHandle<T_2>
where
    Handle<T_2>: address_region::New<T, *mut LocalIsolate>,
{
    DirectHandle::<T_2>::with_object_local_isolate::<T>(object, isolate)
}

#[cfg(feature = "v8")]
impl<T_2: Copy, T: Copy> DirectHandle_2<LocalIsolate, T_2> for T
where
    Handle<T_2>: address_region::New<Self, *mut LocalIsolate>,
{
    #[inline(always)]
    unsafe fn direct_handle(object: Self, isolate: *mut LocalIsolate) -> DirectHandle<T_2> {
        direct_handle_tagged_local_isolate::<T, T_2>(object, isolate)
    }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn direct_handle_tagged_local_heap<T: Copy>(
    object: Tagged<T>,
    local_heap: *mut LocalHeap,
) -> DirectHandle<T> {
    DirectHandle::<T>::with_object_and_local_heap::<Tagged<T>>(object, local_heap)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn direct_handle_ptr<T: Copy>(object: *const T, isolate: *mut Isolate) -> DirectHandle<T> {
    direct_handle_tagged::<Tagged<T>, T>(<Tagged<T>>::from_ptr(object), isolate)
}

pub trait DirectHandle_3<T, T_2>: Sized {
    unsafe fn direct_handle(object: Self, isolate: *mut T) -> DirectHandle<T_2>;
}

#[cfg(feature = "v8")]
impl<T: Copy> DirectHandle_3<Isolate, T> for *const T {
    #[inline(always)]
    unsafe fn direct_handle(object: Self, isolate: *mut Isolate) -> DirectHandle<T> {
        direct_handle_ptr::<T>(object, isolate)
    }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn direct_handle_ptr_local_isolate<T: Copy>(
    object: *const T,
    isolate: *mut LocalIsolate,
) -> DirectHandle<T> {
    direct_handle_tagged_local_isolate::<Tagged<T>, T>(<Tagged<T>>::from_ptr(object), isolate)
}

#[cfg(feature = "v8")]
impl<T: Copy> DirectHandle_3<LocalIsolate, T> for *const T {
    #[inline(always)]
    unsafe fn direct_handle(object: Self, isolate: *mut LocalIsolate) -> DirectHandle<T> {
        direct_handle_ptr_local_isolate::<T>(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl HandleScope {
    #[inline(always)]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let data = Isolate::handle_scope_data(isolate);
        let this = Self { isolate, prev_next: (*data).next, prev_limit: (*data).limit };
        (*data).level_ = (*data).level_.wrapping_add(1);
        this
    }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<*mut Isolate, false, (), (), (), false> for HandleScope {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate) -> Self { HandleScope::new(isolate) }
}

#[cfg(feature = "v8")]
impl HandleScope {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let this = Self { isolate: (*other).isolate, prev_next: (*other).prev_next, prev_limit: (*other).prev_limit };
        (*other).isolate = std::ptr::null_mut::<Isolate>();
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

#[cfg(feature = "v8")]
impl Destroy<(), (), (), 0, 0, 0> for HandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { HandleScope::destroy(this) }
}

#[cfg(feature = "v8")]
impl HandleScope {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if (*this).isolate.is_null() {
            (*this).isolate = (*other).isolate;
        } else {
            Self::close_scope((*this).isolate, (*this).prev_next, (*this).prev_limit);
        }
        (*this).prev_next = (*other).prev_next;
        (*this).prev_limit = (*other).prev_limit;
        (*other).isolate = std::ptr::null_mut::<Isolate>();
        this
    }

    /// Close the handle scope resetting limits to a previous state.
    #[inline(always)]
    pub unsafe fn close_scope(isolate: *mut Isolate, mut prev_next: *mut usize, prev_limit: *mut usize) {
        let current = Isolate::handle_scope_data(isolate);
        swap_ref::<*mut usize>(&raw mut (*current).next, &raw mut prev_next);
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
    pub unsafe fn close_and_escape<T: Copy>(this: *mut Self, handle_value: Handle<T>) -> Handle<T> {
        let current = Isolate::handle_scope_data((*this).isolate);
        let value = handle_value.deref();
        // Throw away all handles in the current scope.
        Self::close_scope((*this).isolate, (*this).prev_next, (*this).prev_limit);
        // Allocate one handle in the parent scope.
        let result = Handle::<T>::with_object(value, (*this).isolate);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next = (*current).next;
        (*this).prev_limit = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn close_and_escape_direct_handle<T: Copy>(
        this: *mut Self,
        handle_value: DirectHandle<T>,
    ) -> DirectHandle<T> {
        let current = Isolate::handle_scope_data((*this).isolate);
        let value = handle_value.deref();
        // Throw away all handles in the current scope.
        Self::close_scope((*this).isolate, (*this).prev_next, (*this).prev_limit);
        // Allocate one handle in the parent scope.
        let result = DirectHandle::<T>::with_object(value, (*this).isolate);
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
        let data = Isolate::handle_scope_data(isolate);
        let result = (*data).next;
        if result == (*data).limit {
            return Self::extend_and_create_handle(isolate, value);
        }
        Self::create_handle_unchecked(data, result, value)
    }

    #[inline(always)]
    pub unsafe fn create_handle_unchecked(data: *mut HandleScopeData, result: *mut usize, value: usize) -> *mut usize {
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
            *DetachableVector::<*mut usize>::back(HandleScopeImplementer::blocks(impl_)),
        ) as i32)
    }

    #[inline(never)]
    pub unsafe fn extend(isolate: *mut Isolate) -> *mut usize {
        let current = Isolate::handle_scope_data(isolate);
        let mut result = (*current).next;
        // Make sure there's at least one scope on the stack and that the
        // top of the scope stack isn't a barrier.
        if !Utils::api_check(
            (*current).level_ != (*current).sealed_level,
            c"v8::HandleScope::CreateHandle()".as_ptr(),
            c"Cannot create a handle without a HandleScope".as_ptr(),
        ) {
            return std::ptr::null_mut::<usize>();
        }
        let impl_ = Isolate::handle_scope_implementer(isolate);
        // If there's more room in the last block, we use that. This is used
        // for fast creation of scopes after scope barriers.
        if !DetachableVectorBase::empty(HandleScopeImplementer::blocks(impl_) as *const DetachableVectorBase) {
            let limit = (*DetachableVector::<*mut usize>::back(HandleScopeImplementer::blocks(impl_)))
                .offset(HANDLE_BLOCK_SIZE as isize);
            if (*current).limit != limit {
                (*current).limit = limit;
            }
        }
        // If we still haven't found a slot for the handle, we extend the
        // current handle scope by allocating a new handle block.
        if result == (*current).limit {
            // If there's a spare block, use it for growing the current scope.
            result = HandleScopeImplementer::get_spare_or_new_block(impl_);
            // Add the extension to the global list of blocks, but count the
            // extension as part of the current scope.
            DetachableVector::<*mut usize>::push_back(HandleScopeImplementer::blocks(impl_), &raw const result);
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
