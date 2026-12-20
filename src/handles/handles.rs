// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.cc, src/handles/handles.h

use crate::include::v8_maybe;
use crate::include::v8_internal::{HandleScopeData, WrappedIterator};
use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
use crate::lib::absl::types::internal::span::Data;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::ostream::ostream;
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::utility::swap_mut;
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::base::small_vector;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::string_format::PrintArrayType;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
#[cfg(feature = "v8")]
use crate::include::v8_handle_base::{StackAllocated, no_checking_tag};
#[cfg(feature = "v8")]
use crate::src::api::api;
#[cfg(feature = "v8")]
use crate::src::api::api::Utils;
#[cfg(feature = "v8")]
use crate::src::ast::{ast, modules};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins_intl;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler;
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
use crate::src::heap::factory_base;
#[cfg(feature = "v8")]
use crate::src::heap::factory_base::IndirectHandle;
#[cfg(feature = "v8")]
use crate::src::heap::heap_layout::AllowFrom;
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::LocalHeap;
#[cfg(feature = "v8")]
use crate::src::objects::casting;
#[cfg(feature = "v8")]
use crate::src::objects::api_callbacks::InterceptorInfo;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::casting::{AllowFromModule, CastTraitsImpl, UncheckedCast, is_2, is_union_tagged};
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
use crate::src::objects::fixed_array_base::FixedArrayBase;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_primitive_array::ByteArray;
#[cfg(feature = "v8")]
use crate::src::objects::foreign::Foreign;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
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
};
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::module::{
    CastTraitsInState, InState, InState2, InState3, InStateLinked, InState_2, JSModuleNamespace, Module, ModuleStatus,
};
#[cfg(feature = "v8")]
use crate::src::objects::name::{Name, Symbol};
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Brief, Object, print_brief};
#[cfg(feature = "v8")]
use crate::src::objects::oddball::{Null, True, Undefined};
#[cfg(feature = "v8")]
use crate::src::objects::property_array::PropertyArray;
#[cfg(feature = "v8")]
use crate::src::objects::property_cell::PropertyCell;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqTwoByteString, String};
#[cfg(feature = "v8")]
use crate::src::objects::struct_::{AccessorPair, Tuple2};
#[cfg(feature = "v8")]
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
#[cfg(feature = "v8")]
use crate::src::objects::synthetic_module::SyntheticModule;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion,
};
#[cfg(feature = "v8")]
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo};
#[cfg(feature = "v8")]
use crate::src::objects::union::{
    JSAny, JSCallable, JSPrototype, Number, Union, Union4, UnionContextCell, UnionStringFunctionTemplateInfo,
};
#[cfg(feature = "v8")]
use crate::src::utils::detachable_vector::{DetachableVector, DetachableVectorBase};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmExceptionPackage, WasmExportedFunction, WasmInstanceObject, WasmMemoryObject,
    WasmNull, WasmTagObject,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::interpreter::bytecode_generator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::oddball::Boolean;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::ExternalString;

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
pub type HandleLinked = Handle<
    InState3<
        Module,
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluated as i32 },
        { ModuleStatus::EvaluatedError as i32 },
    >,
>;

#[cfg(feature = "v8")]
pub type HandleEvaluatingAsync = Handle<
    InState3<
        SourceTextModule,
        { ModuleStatus::EvaluatingAsync as i32 },
        { ModuleStatus::Evaluating as i32 },
        { ModuleStatus::Evaluated as i32 },
    >,
>;

#[cfg(feature = "v8")]
pub type HandleLinking = Handle<
    InState_2<
        SourceTextModule,
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluating as i32 },
    >,
>;

#[cfg(feature = "v8")]
pub type HandlePreLinkingSourceTextModule = Handle<
    InState_2<
        SourceTextModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

#[cfg(feature = "v8")]
pub type HandlePreLinkingSyntheticModule = Handle<
    InState_2<
        SyntheticModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

#[cfg(feature = "v8")]
pub type HandleMap = Handle<Union4<JSReceiver, Map, Tuple2, TheHole>>;

#[cfg(feature = "v8")]
pub type HandleSwissNameDictionary = Handle<Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>>;

#[cfg(feature = "v8")]
pub type HandleUndefined = Handle<Union4<Smi, Undefined, HeapNumber, BigInt>>;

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
        self.deref_3()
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
    pub unsafe fn deref_3(self) -> TaggedUnion<T> {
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
    pub unsafe fn deref_2(self) -> TaggedUnion<T, TaggedObject> {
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
    pub unsafe fn with_object_tagged_2(object: TaggedUnion<T>, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.base.ptr(), isolate), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_tagged(object: TaggedUnion<T, TaggedObject>, isolate: *mut Isolate) -> Self {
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

impl<T: Copy> v8_maybe::New for Handle<T> {
    #[inline(always)]
    unsafe fn new() -> Self { Handle::<T>::new() }
}

#[cfg(feature = "v8")]
impl<S: Copy, T: Copy> api::New<Handle<S>, S> for Handle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<S>) -> Self { Handle::<T>::from_handle::<S>(handle) }
}

#[cfg(feature = "v8")]
impl<T: Copy> PatchValue<Tagged<T>> for Handle<T> {
    #[inline(always)]
    unsafe fn patch_value(this: *mut Self, new_value: Tagged<T>) { Handle::<T>::patch_value(this, new_value) }
}

#[cfg(feature = "v8")]
rt::forward!(Handle<Object> as PatchValue<TaggedObject>: patch_value(this: *mut Self, new_value: TaggedObject) = Handle::<Object>::patch_value_object);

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
pub type DirectHandleModule = DirectHandle<
    InState3<
        Module,
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluated as i32 },
        { ModuleStatus::EvaluatedError as i32 },
    >,
>;

#[cfg(feature = "v8")]
pub type DirectHandleSourceTextModuleEvaluatingAsync = DirectHandle<
    InState3<
        SourceTextModule,
        { ModuleStatus::EvaluatingAsync as i32 },
        { ModuleStatus::Evaluating as i32 },
        { ModuleStatus::Evaluated as i32 },
    >,
>;

#[cfg(feature = "v8")]
pub type DirectHandleSourceTextModulePreLinking = DirectHandle<
    InState_2<
        SourceTextModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

#[cfg(feature = "v8")]
pub type DirectHandleSyntheticModule = DirectHandle<
    InState_2<
        SyntheticModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

#[cfg(feature = "v8")]
pub type DirectHandleSmi = DirectHandle<Union4<Smi, Undefined, HeapNumber, BigInt>>;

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
    pub unsafe fn with_object_tagged_2(object: TaggedUnion<T>, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<T>::with_object_tagged_2(object, isolate), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_tagged(object: TaggedUnion<T, TaggedObject>, isolate: *mut Isolate) -> Self {
        Self { handle: Handle::<T>::with_object_tagged(object, isolate), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_local_isolate<U: Copy>(object: U, isolate: *mut LocalIsolate) -> Self
    where
        Handle<T>: New<U, *mut LocalIsolate>,
    {
        Self { handle: <Handle<T> as New<U, *mut LocalIsolate>>::new(object, isolate), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn with_object_and_local_heap<U: Copy>(object: U, local_heap: *mut LocalHeap) -> Self
    where
        Handle<T>: New<U, *mut LocalHeap>,
    {
        Self { handle: <Handle<T> as New<U, *mut LocalHeap>>::new(object, local_heap), _of: std::marker::PhantomData }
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
    pub unsafe fn from_direct_handle_js_prototype(handle: DirectHandle<JSPrototype>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSPrototype>(handle.handle), _of: std::marker::PhantomData }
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
    pub unsafe fn from_direct_handle_js_callable(handle: DirectHandle<JSCallable>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSCallable>(handle.handle), _of: std::marker::PhantomData }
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
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_direct_handle(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
    ) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>(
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
    pub unsafe fn from_direct_handle_js_any(handle: DirectHandle<JSAny>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSAny>(handle.handle), _of: std::marker::PhantomData }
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
    pub unsafe fn from_handle_module(handle: Handle<InState<Module, { ModuleStatus::Evaluated as i32 }>>) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<InState<Module, { ModuleStatus::Evaluated as i32 }>>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_module_2(
        handle: Handle<InState<Module, { ModuleStatus::EvaluatedError as i32 }>>,
    ) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<InState<Module, { ModuleStatus::EvaluatedError as i32 }>>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_module_3(handle: Handle<InState<Module, { ModuleStatus::Linked as i32 }>>) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<InState<Module, { ModuleStatus::Linked as i32 }>>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_module_5(handle: Handle<InState<Module, { ModuleStatus::Linking as i32 }>>) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<InState<Module, { ModuleStatus::Linking as i32 }>>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_module_6(handle: Handle<InState<Module, { ModuleStatus::PreLinking as i32 }>>) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<InState<Module, { ModuleStatus::PreLinking as i32 }>>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_handle_3(
        handle: Handle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
    ) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_handle(
        handle: Handle<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>(
                handle,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_handle_2(
        handle: Handle<InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>,
    ) -> Self {
        Self {
            handle: Handle::<T>::from_handle::<InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>(handle),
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
    pub unsafe fn from_handle_js_any(handle: Handle<JSAny>) -> Self {
        Self { handle: Handle::<T>::from_handle::<JSAny>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_number(handle: Handle<Number>) -> Self {
        Self { handle: Handle::<T>::from_handle::<Number>(handle), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_handle_undefined_union(handle: Handle<Union<Undefined, FixedArray>>) -> Self {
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
    pub unsafe fn deref_3(self) -> TaggedUnion<T> { self.handle.deref_3() }

    #[cfg(feature = "v8")]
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
impl<const N: i32, const M: i32> DirectHandle<InState2<SourceTextModule, N, M>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_direct_handle_2(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Self {
        Self {
            handle: Handle::<InState2<SourceTextModule, N, M>>::from_handle::<
                InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
            >(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: i32> DirectHandle<InStateLinked<N>> {
    #[inline(always)]
    pub unsafe fn from_handle_module_4(
        handle: Handle<InState<Module, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Self {
        Self {
            handle: Handle::<InStateLinked<N>>::from_handle::<InState<Module, { ModuleStatus::EvaluatingAsync as i32 }>>(
                handle,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> v8_maybe::New for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new() -> Self { DirectHandle::<T>::new() }
}

#[cfg(feature = "v8")]
impl<T: Copy> compiler::New<Tagged<T>, Isolate> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, isolate: *mut Isolate) -> Self { DirectHandle::<T>::with_object(object, isolate) }
}

#[cfg(feature = "v8")]
rt::forward!(DirectHandle<FieldType> as compiler::New<Tagged<FieldType, TaggedObject>, Isolate>: new(object: Tagged<FieldType, TaggedObject>, isolate: *mut Isolate) -> Self = DirectHandle::<FieldType>::with_object_field_type);
#[cfg(feature = "v8")]
rt::forward!(DirectHandle<HeapObject> as compiler::New<TaggedHeapObject, Isolate>: new(object: TaggedHeapObject, isolate: *mut Isolate) -> Self = DirectHandle::<HeapObject>::with_object_heap_object);
#[cfg(feature = "v8")]
rt::forward!(DirectHandle<Object> as compiler::New<TaggedObject, Isolate>: new(object: TaggedObject, isolate: *mut Isolate) -> Self = DirectHandle::<Object>::with_object_object);
#[cfg(feature = "unittests")]
rt::forward!(DirectHandle<ReadOnly<FixedArray>> as compiler::New<TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>, Isolate>: new(object: TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>, isolate: *mut Isolate) -> Self = DirectHandle::<ReadOnly<FixedArray>>::with_object_fixed_array);
#[cfg(feature = "unittests")]
rt::forward!(DirectHandle<ReadOnly<InternalizedString>> as compiler::New<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>, Isolate>: new(object: TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>, isolate: *mut Isolate) -> Self = DirectHandle::<ReadOnly<InternalizedString>>::with_object_internalized_string);
#[cfg(feature = "v8")]
rt::forward!(DirectHandle<ReadOnly<Null>> as compiler::New<TaggedReadOnly<ReadOnly<Null>, Tagged<Null>>, Isolate>: new(object: TaggedReadOnly<ReadOnly<Null>, Tagged<Null>>, isolate: *mut Isolate) -> Self = DirectHandle::<ReadOnly<Null>>::with_object_null);
#[cfg(feature = "v8")]
rt::forward!(DirectHandle<ReadOnly<Undefined>> as compiler::New<TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>, Isolate>: new(object: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>, isolate: *mut Isolate) -> Self = DirectHandle::<ReadOnly<Undefined>>::with_object_undefined);
#[cfg(feature = "v8")]
rt::forward!(DirectHandle<Smi> as compiler::New<TaggedSmi, Isolate>: new(object: TaggedSmi, isolate: *mut Isolate) -> Self = DirectHandle::<Smi>::with_object_smi);

#[cfg(feature = "v8")]
impl<T: Copy> compiler::New<TaggedUnion<T>, Isolate> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T>, isolate: *mut Isolate) -> Self {
        DirectHandle::<T>::with_object_tagged_2(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> compiler::New<TaggedUnion<T, TaggedObject>, Isolate> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T, TaggedObject>, isolate: *mut Isolate) -> Self {
        DirectHandle::<T>::with_object_tagged(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy> compiler::New<U, LocalIsolate> for DirectHandle<T>
where
    Handle<T>: New<U, *mut LocalIsolate>,
{
    #[inline(always)]
    unsafe fn new(object: U, isolate: *mut LocalIsolate) -> Self {
        DirectHandle::<T>::with_object_local_isolate::<U>(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<BigInt>, BigInt> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<BigInt>) -> Self { DirectHandle::<T>::from_direct_handle_bigint(handle) }
}

#[cfg(feature = "v8")]
rt::forward!(DirectHandle<FixedArray> as api::New<DirectHandle<GlobalDictionary>, GlobalDictionary>: new(handle: DirectHandle<GlobalDictionary>) -> Self = DirectHandle::<FixedArray>::from_direct_handle_global_dictionary);

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<NameDictionary>, NameDictionary> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<NameDictionary>) -> Self {
        DirectHandle::<T>::from_direct_handle_name_dictionary(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<NumberDictionary>, NumberDictionary> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<NumberDictionary>) -> Self {
        DirectHandle::<T>::from_direct_handle_number_dictionary(handle)
    }
}

#[cfg(feature = "v8")]
rt::forward!(DirectHandle<FixedArray> as api::New<DirectHandle<SimpleNameDictionary>, SimpleNameDictionary>: new(handle: DirectHandle<SimpleNameDictionary>) -> Self = DirectHandle::<FixedArray>::from_direct_handle_simple_name_dictionary);
#[cfg(feature = "v8")]
rt::forward!(DirectHandle<FixedArray> as api::New<DirectHandle<SimpleNumberDictionary>, SimpleNumberDictionary>: new(handle: DirectHandle<SimpleNumberDictionary>) -> Self = DirectHandle::<FixedArray>::from_direct_handle_simple_number_dictionary);

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSFunction>, JSFunction> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSFunction>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_function(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSObject>, JSObject> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSObject>) -> Self { DirectHandle::<T>::from_direct_handle_js_object(handle) }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSReceiver>, JSReceiver> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSReceiver>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_receiver(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<Name>, Name> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Name>) -> Self { DirectHandle::<T>::from_direct_handle_name(handle) }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<String>, String> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<String>) -> Self { DirectHandle::<T>::from_direct_handle(handle) }
}

#[cfg(feature = "builtins")]
impl<T: Copy> api::New<DirectHandle<SwissNameDictionary>, SwissNameDictionary> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<SwissNameDictionary>) -> Self {
        DirectHandle::<T>::from_direct_handle_swiss_name_dictionary(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSPrototype>, JSPrototype> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSPrototype>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_prototype(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> builtins_intl::New<JSDateTimeFormat> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSDateTimeFormat>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_date_time_format(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSModuleNamespace>, JSModuleNamespace> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSModuleNamespace>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_module_namespace(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> builtins_intl::New<JSNumberFormat> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSNumberFormat>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_number_format(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSTypedArray>, JSTypedArray> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSTypedArray>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_typed_array(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSArrayBuffer>, JSArrayBuffer> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSArrayBuffer>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_array_buffer(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSPromise>, JSPromise> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSPromise>) -> Self { DirectHandle::<T>::from_direct_handle_js_promise(handle) }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSTemporalPlainDate>, JSTemporalPlainDate> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSTemporalPlainDate>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_temporal_plain_date(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSTemporalPlainMonthDay>, JSTemporalPlainMonthDay> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSTemporalPlainMonthDay>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_temporal_plain_month_day(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSTemporalPlainTime>, JSTemporalPlainTime> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSTemporalPlainTime>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_temporal_plain_time(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSTemporalPlainYearMonth>, JSTemporalPlainYearMonth> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSTemporalPlainYearMonth>) -> Self {
        DirectHandle::<T>::from_direct_handle_js_temporal_plain_year_month(handle)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> bytecode_generator::New for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<InternalizedString>) -> Self {
        DirectHandle::<T>::from_direct_handle_internalized_string(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<Symbol>, Symbol> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Symbol>) -> Self { DirectHandle::<T>::from_direct_handle_symbol(handle) }
}

#[cfg(feature = "unittests")]
rt::forward!(DirectHandle<Object> as api::New<DirectHandle<Boolean>, Boolean>: new(handle: DirectHandle<Boolean>) -> Self = DirectHandle::<Object>::from_direct_handle_boolean);
#[cfg(feature = "unittests")]
rt::forward!(DirectHandle<Object> as api::New<DirectHandle<HeapNumber>, HeapNumber>: new(handle: DirectHandle<HeapNumber>) -> Self = DirectHandle::<Object>::from_direct_handle_heap_number);
#[cfg(feature = "v8")]
rt::forward!(DirectHandle<Object> as api::New<DirectHandle<HeapObject>, HeapObject>: new(handle: DirectHandle<HeapObject>) -> Self = DirectHandle::<Object>::from_direct_handle_heap_object);

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<Null>, Null> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Null>) -> Self { DirectHandle::<T>::from_direct_handle_null(handle) }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<Smi>, Smi> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Smi>) -> Self { DirectHandle::<T>::from_direct_handle_smi(handle) }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<Undefined>, Undefined> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<Undefined>) -> Self { DirectHandle::<T>::from_direct_handle_undefined(handle) }
}

#[cfg(feature = "v8")]
rt::forward!(DirectHandle<Object> as api::New<DirectHandle<UnionStringFunctionTemplateInfo>, UnionStringFunctionTemplateInfo>: new(handle: DirectHandle<UnionStringFunctionTemplateInfo>) -> Self = DirectHandle::<Object>::from_direct_handle_smi_union_2);

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<JSAny>, JSAny> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<JSAny>) -> Self { DirectHandle::<T>::from_direct_handle_js_any(handle) }
}

#[cfg(feature = "v8")]
rt::forward!(DirectHandle<Object> as api::New<DirectHandle<Number>, Number>: new(handle: DirectHandle<Number>) -> Self = DirectHandle::<Object>::from_direct_handle_number);

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<SeqOneByteString>, SeqOneByteString> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<SeqOneByteString>) -> Self {
        DirectHandle::<T>::from_direct_handle_seq_one_byte_string(handle)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<DirectHandle<SeqTwoByteString>, SeqTwoByteString> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: DirectHandle<SeqTwoByteString>) -> Self {
        DirectHandle::<T>::from_direct_handle_seq_two_byte_string(handle)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DirectHandle<String> as api::New<DirectHandle<ExternalString>, ExternalString>: new(handle: DirectHandle<ExternalString>) -> Self = DirectHandle::<String>::from_direct_handle_external_string);

#[cfg(feature = "v8")]
impl<T: Copy> api::New<Handle<T>, T> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<T>) -> Self { DirectHandle::<T>::from_handle(handle) }
}

pub trait PatchValue<T>: Sized {
    unsafe fn patch_value(this: *mut Self, new_value: T);
}

#[inline(always)]
pub unsafe fn indirect_handle<T: Copy>(handle: DirectHandle<T>) -> Handle<T> { handle.handle }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn indirect_handle_with_isolate<T: Copy>(handle: DirectHandle<T>, isolate: *mut Isolate) -> Handle<T> {
    handle.handle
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
impl<T: Copy> v8_maybe::New for DirectHandleUnchecked<T> {
    #[inline(always)]
    unsafe fn new() -> Self { DirectHandleUnchecked::<T>::new() }
}

#[cfg(feature = "v8")]
impl<T: Copy> small_vector::New<DirectHandle<T>> for DirectHandleUnchecked<T> {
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
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        VectorConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
    {
        Self {
            backing: vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::new_copy(
                &raw const (*other).backing,
            ),
            _of: std::marker::PhantomData,
        }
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
    pub unsafe fn new_isolate(isolate: *mut Isolate, n: usize) -> Self
    where
        VectorConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
    {
        Self {
            backing: vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::with_n(n),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>> {
        WrappedIterator::<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>>::new(vector::<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
        >::begin_mut(
            &raw mut (*this).backing
        ))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>> {
        WrappedIterator::<__wrap_iter<*mut DirectHandleUnchecked<T>>, DirectHandle<T>>::new(vector::<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
        >::end_mut(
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
    pub unsafe fn index_mut(this: *mut Self, n: usize) -> *mut DirectHandle<T> {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::index_mut(&raw mut (*this).backing, n)
            as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn data_mut(this: *mut Self) -> *mut DirectHandle<T> {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::data_mut(&raw mut (*this).backing)
            as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const DirectHandle<T> {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::data(&raw const (*this).backing)
            as *const DirectHandle<T>
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: DirectHandle<T>)
    where
        __split_buffer<DirectHandleUnchecked<T>>: rt::Destroy,
    {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::push_back_move(
            &raw mut (*this).backing,
            DirectHandleUnchecked::<T>::from_direct_handle(x),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back<U: Copy>(this: *mut Self, args: U, args_2: *mut Isolate)
    where
        __split_buffer<DirectHandleUnchecked<T>>: rt::Destroy,
        DirectHandle<T>: compiler::New<U, Isolate>,
    {
        vector::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::push_back_move(
            &raw mut (*this).backing,
            DirectHandleUnchecked::<T>::from_direct_handle(<DirectHandle<T> as compiler::New<U, Isolate>>::new(
                args, args_2,
            )),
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
rt::forward!(DirectHandleVector<AccessorPair> as NewWithZone<*mut DirectHandleVector<AccessorPair>, (), false, (), (), false>: new(other: *mut Self) -> Self = DirectHandleVector::<AccessorPair>::new_move);
#[cfg(feature = "v8")]
rt::forward!(DirectHandleVector<AccessorPair> as AssignMove<*mut DirectHandleVector<AccessorPair>, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = DirectHandleVector::<AccessorPair>::assign_move);

#[cfg(feature = "v8")]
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

impl<T: Copy> rt::Destroy for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleVector<T>) { DirectHandleVector::<T>::destroy(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> api::New<*mut Isolate, Isolate> for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate) -> Self { DirectHandleVector::<T>::new(isolate) }
}

#[cfg(feature = "v8")]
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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, const SIZE: usize> DirectHandleSmallVector<T, SIZE> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<DirectHandleUnchecked<T>, SIZE>>::destroy(&raw mut (*this).backing);
    }

    #[inline]
    pub unsafe fn construct<IsolateT: Copy, const N: usize>(this: *mut Self, isolate: *mut IsolateT) {
        (*this).backing = rt::zeroed::<SmallVector<DirectHandleUnchecked<T>, SIZE>>();
        <SmallVector<DirectHandleUnchecked<T>, SIZE>>::construct::<N>(&raw mut (*this).backing);
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandle<T> {
        <SmallVector<DirectHandleUnchecked<T>, SIZE>>::data_mut(&raw mut (*this).backing) as *mut DirectHandle<T>
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator<*mut DirectHandleUnchecked<T>, DirectHandle<T>> {
        WrappedIterator::<*mut DirectHandleUnchecked<T>, DirectHandle<T>>::new(<SmallVector<
            DirectHandleUnchecked<T>,
            SIZE,
        >>::begin_mut(
            &raw mut (*this).backing
        ))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator<*mut DirectHandleUnchecked<T>, DirectHandle<T>> {
        WrappedIterator::<*mut DirectHandleUnchecked<T>, DirectHandle<T>>::new(<SmallVector<
            DirectHandleUnchecked<T>,
            SIZE,
        >>::end_mut(
            &raw mut (*this).backing
        ))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        <SmallVector<DirectHandleUnchecked<T>, SIZE>>::size(&raw const (*this).backing)
    }

    #[inline]
    pub unsafe fn index_mut(this: *mut Self, n: usize) -> *mut DirectHandle<T> {
        <SmallVector<DirectHandleUnchecked<T>, SIZE>>::index_mut(&raw mut (*this).backing, n) as *mut DirectHandle<T>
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

#[cfg(feature = "v8")]
pub type MapHandles = DirectHandleSmallVector<Map, 4>;

impl<T: Copy> DirectHandleSmallVector<T, 4> {
    #[inline]
    pub unsafe fn index(this: *const Self, n: usize) -> *const DirectHandle<T> {
        <SmallVector<DirectHandleUnchecked<T>, 4>>::index(&raw const (*this).backing, n) as *const DirectHandle<T>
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
        Self { location: LocalHandleScope::get_handle(LocalIsolate::heap_mut(isolate), object) }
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
pub unsafe fn is_js_any<T: Copy, U: Copy>(value: Handle<JSAny>) -> bool
where
    U: AllowFrom<TaggedObject, ()>,
{
    is_union_tagged::<JSAny, TaggedObject, T, U, ()>(value.deref_2())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_in_state<U: Copy, T: Copy>(value: Handle<U>) -> bool
where
    CastTraitsInState<T>: AllowFromModule<U>,
{
    casting::is_in_state::<U, T>(value.deref())
}

pub trait Is<T, U, V, W, X, Y, Z, T2, const N: bool>: Sized {
    unsafe fn is(value: Self) -> bool;
}

#[inline]
pub unsafe fn unchecked_cast<From: Copy, To: Copy>(value: Handle<From>) -> Handle<To> {
    Handle::<To>::with_location(value.base.location())
}

#[cfg(feature = "v8")]
impl<To: Copy, From: Copy> UncheckedCast<Handle<To>, To, From> for Handle<From> {
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> Handle<To> { unchecked_cast::<From, To>(value) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Handle<ReadOnly<T>> {
    #[inline(always)]
    pub unsafe fn with_object_read_only(object: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::with_object(object.base.base.base.ptr(), isolate), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> New<Tagged<T>, *mut Isolate> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, isolate: *mut Isolate) -> Self { Handle::<T>::with_object(object, isolate) }
}

#[cfg(feature = "v8")]
rt::forward!(Handle<HeapObject> as New<TaggedHeapObject, *mut Isolate>: new(object: TaggedHeapObject, isolate: *mut Isolate) -> Self = Handle::<HeapObject>::with_object_heap_object);
#[cfg(feature = "v8")]
rt::forward!(Handle<Object> as New<TaggedObject, *mut Isolate>: new(object: TaggedObject, isolate: *mut Isolate) -> Self = Handle::<Object>::with_object_object);

#[cfg(feature = "v8")]
impl<T: Copy> New<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, *mut Isolate> for Handle<ReadOnly<T>> {
    #[inline(always)]
    unsafe fn new(object: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, isolate: *mut Isolate) -> Self {
        Handle::<ReadOnly<T>>::with_object_read_only(object, isolate)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Handle<Smi> as New<TaggedSmi, *mut Isolate>: new(object: TaggedSmi, isolate: *mut Isolate) -> Self = Handle::<Smi>::with_object_smi);

#[cfg(feature = "v8")]
impl<T: Copy> New<TaggedUnion<T>, *mut Isolate> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T>, isolate: *mut Isolate) -> Self {
        Handle::<T>::with_object_tagged_2(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> New<TaggedUnion<T, TaggedObject>, *mut Isolate> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T, TaggedObject>, isolate: *mut Isolate) -> Self {
        Handle::<T>::with_object_tagged(object, isolate)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> New<Tagged<T>, *mut LocalIsolate> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, isolate: *mut LocalIsolate) -> Self {
        Handle::<T>::with_object_local_isolate(object, isolate)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Handle<HeapObject> as New<TaggedHeapObject, *mut LocalIsolate>: new(object: TaggedHeapObject, isolate: *mut LocalIsolate) -> Self = Handle::<HeapObject>::with_object_local_isolate_heap_object);
#[cfg(feature = "v8")]
rt::forward!(Handle<Object> as New<TaggedObject, *mut LocalIsolate>: new(object: TaggedObject, isolate: *mut LocalIsolate) -> Self = Handle::<Object>::with_object_local_isolate_object);
#[cfg(feature = "v8")]
rt::forward!(Handle<ReadOnly<Undefined>> as New<TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>, *mut LocalIsolate>: new(object: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>, isolate: *mut LocalIsolate) -> Self = Handle::<ReadOnly<Undefined>>::with_object_local_isolate_undefined);
#[cfg(feature = "v8")]
rt::forward!(Handle<Smi> as New<TaggedSmi, *mut LocalIsolate>: new(object: TaggedSmi, isolate: *mut LocalIsolate) -> Self = Handle::<Smi>::with_object_local_isolate_smi);

#[cfg(feature = "v8")]
impl<T: Copy> New<Tagged<T>, *mut LocalHeap> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, local_heap: *mut LocalHeap) -> Self {
        Handle::<T>::with_object_and_local_heap(object, local_heap)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Handle<HeapObject> as New<TaggedHeapObject, *mut LocalHeap>: new(object: TaggedHeapObject, local_heap: *mut LocalHeap) -> Self = Handle::<HeapObject>::with_object_and_local_heap_heap_object);
#[cfg(feature = "v8")]
rt::forward!(Handle<Object> as New<TaggedObject, *mut LocalHeap>: new(object: TaggedObject, local_heap: *mut LocalHeap) -> Self = Handle::<Object>::with_object_and_local_heap_object);
#[cfg(feature = "unittests")]
rt::forward!(Handle<Smi> as New<TaggedSmi, *mut LocalHeap>: new(object: TaggedSmi, local_heap: *mut LocalHeap) -> Self = Handle::<Smi>::with_object_and_local_heap_smi);

pub trait New<T, U>: Sized {
    unsafe fn new(object: T, isolate: U) -> Self;
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn handle<T: Copy, T_2: Copy>(object: T, isolate: *mut Isolate) -> Handle<T_2>
where
    Handle<T_2>: New<T, *mut Isolate>,
{
    <Handle<T_2> as New<T, *mut Isolate>>::new(object, isolate)
}

#[cfg(feature = "v8")]
impl<T_2: Copy, T: Copy> modules::Handle<Isolate, T_2> for T
where
    Handle<T_2>: New<Self, *mut Isolate>,
{
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: *mut Isolate) -> Handle<T_2> { handle::<T, T_2>(object, isolate) }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn handle_local_isolate<T: Copy, T_2: Copy>(object: T, isolate: *mut LocalIsolate) -> Handle<T_2>
where
    Handle<T_2>: New<T, *mut LocalIsolate>,
{
    <Handle<T_2> as New<T, *mut LocalIsolate>>::new(object, isolate)
}

#[cfg(feature = "v8")]
impl<T_2: Copy, T: Copy> modules::Handle<LocalIsolate, T_2> for T
where
    Handle<T_2>: New<Self, *mut LocalIsolate>,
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
    Handle<T_2>: New<T, *mut LocalHeap>,
{
    <Handle<T_2> as New<T, *mut LocalHeap>>::new(object, local_heap)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn handle_ptr<T: Copy>(object: *const T, isolate: *mut Isolate) -> Handle<T> {
    handle::<Tagged<T>, T>(<Tagged<T>>::from_ptr(object), isolate)
}

#[cfg(feature = "v8")]
impl<T: Copy> factory_base::Handle<Isolate, T> for *const T {
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: *mut Isolate) -> Handle<T> { handle_ptr::<T>(object, isolate) }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn handle_ptr_local_isolate<T: Copy>(object: *const T, isolate: *mut LocalIsolate) -> Handle<T> {
    handle_local_isolate::<Tagged<T>, T>(<Tagged<T>>::from_ptr(object), isolate)
}

#[cfg(feature = "v8")]
impl<T: Copy> factory_base::Handle<LocalIsolate, T> for *const T {
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: *mut LocalIsolate) -> Handle<T> {
        handle_ptr_local_isolate::<T>(object, isolate)
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn print_code<T: Copy>(os: *mut ostream, handle: Handle<T>) -> *mut ostream {
    print_brief(os, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(handle.deref().base.base))
}

#[cfg(feature = "v8")]
rt::forward!(*mut ostream as PrintArrayType<Handle<Code>, Code>: print_array_type(os: Self, handle: Handle<Code>) -> Self = print_code::<Code>);
#[cfg(feature = "v8")]
rt::forward!(*mut ostream as PrintArrayType<Handle<FeedbackCell>, FeedbackCell>: print_array_type(os: Self, handle: Handle<FeedbackCell>) -> Self = print_code::<FeedbackCell>);
#[cfg(feature = "v8")]
rt::forward!(*mut ostream as PrintArrayType<Handle<FunctionTemplateInfo>, FunctionTemplateInfo>: print_array_type(os: Self, handle: Handle<FunctionTemplateInfo>) -> Self = print_code::<FunctionTemplateInfo>);
#[cfg(feature = "v8")]
rt::forward!(*mut ostream as PrintArrayType<Handle<JSObject>, JSObject>: print_array_type(os: Self, handle: Handle<JSObject>) -> Self = print_code::<JSObject>);
#[cfg(feature = "v8")]
rt::forward!(*mut ostream as PrintArrayType<Handle<Map>, Map>: print_array_type(os: Self, handle: Handle<Map>) -> Self = print_code::<Map>);
#[cfg(feature = "v8")]
rt::forward!(*mut ostream as PrintArrayType<Handle<Name>, Name>: print_array_type(os: Self, handle: Handle<Name>) -> Self = print_code::<Name>);
#[cfg(feature = "v8")]
rt::forward!(*mut ostream as PrintArrayType<Handle<SharedFunctionInfo>, SharedFunctionInfo>: print_array_type(os: Self, handle: Handle<SharedFunctionInfo>) -> Self = print_code::<SharedFunctionInfo>);
#[cfg(feature = "v8")]
rt::forward!(*mut ostream as PrintArrayType<Handle<HeapObject>, HeapObject>: print_array_type(os: Self, handle: Handle<HeapObject>) -> Self = print_heap_object);
#[cfg(feature = "v8")]
rt::forward!(*mut ostream as PrintArrayType<Handle<UnionContextCell>, UnionContextCell>: print_array_type(os: Self, handle: Handle<UnionContextCell>) -> Self = print_map);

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
    is_union_tagged::<U, TaggedHeapObject, T, V, ()>(value.deref_3())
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
    CastTraitsInState<
        InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
    >: AllowFromModule<U>,
{
    casting::is_in_state::<
        U,
        InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
    >(value.deref())
}

#[inline]
pub unsafe fn unchecked_cast_direct_handle<From: Copy, To: Copy>(value: DirectHandle<From>) -> DirectHandle<To> {
    DirectHandle::<To>::from_handle(unchecked_cast::<From, To>(value.handle))
}

#[cfg(feature = "v8")]
impl<To: Copy, From: Copy> UncheckedCast<DirectHandle<To>, To, From> for DirectHandle<From> {
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> DirectHandle<To> { unchecked_cast_direct_handle::<From, To>(value) }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn print_property_cell<T: Copy>(os: *mut ostream, handle: DirectHandle<T>) -> *mut ostream {
    print_brief(os, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(handle.deref().base.base))
}

#[cfg(feature = "v8")]
impl<T: Copy> PrintArrayType<DirectHandle<T>, T> for *mut ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, handle: DirectHandle<T>) -> Self { print_property_cell::<T>(os, handle) }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn direct_handle_tagged<T: Copy, T_2: Copy>(object: T, isolate: *mut Isolate) -> DirectHandle<T_2>
where
    DirectHandle<T_2>: compiler::New<T, Isolate>,
{
    <DirectHandle<T_2> as compiler::New<T, Isolate>>::new(object, isolate)
}

#[cfg(feature = "v8")]
impl<T_2: Copy, T: Copy> ast::DirectHandle<Isolate, T_2> for T
where
    DirectHandle<T_2>: compiler::New<Self, Isolate>,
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
    Handle<T_2>: New<T, *mut LocalIsolate>,
{
    DirectHandle::<T_2>::with_object_local_isolate::<T>(object, isolate)
}

#[cfg(feature = "v8")]
impl<T_2: Copy, T: Copy> ast::DirectHandle<LocalIsolate, T_2> for T
where
    Handle<T_2>: New<Self, *mut LocalIsolate>,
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

#[cfg(feature = "v8")]
impl<T: Copy> factory_base::DirectHandle<Isolate, T> for *const T {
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
impl<T: Copy> factory_base::DirectHandle<LocalIsolate, T> for *const T {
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
rt::forward!(HandleScope as NewWithZone<*mut Isolate, (), false, (), (), false>: new(isolate: *mut Isolate) -> Self = Self::new);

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
rt::forward!(HandleScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
        swap_mut::<*mut usize>(&raw mut (*current).next, &raw mut prev_next);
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
