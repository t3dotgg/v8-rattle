// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope;
use crate::include::v8_internal::{HandleHelper, Internals, ValueHelper, WrappedIterator};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::utility::swap_ref;
use crate::lib::vector::{VectorConstructTransaction, vector};
#[cfg(feature = "v8")]
use crate::include::v8_data;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, DataView, SharedArrayBuffer};
#[cfg(feature = "v8")]
use crate::include::v8_container::{Array, Map, Set};
#[cfg(feature = "v8")]
use crate::include::v8_date::Date;
#[cfg(feature = "v8")]
use crate::include::v8_external::External;
#[cfg(feature = "v8")]
use crate::include::v8_function::Function;
#[cfg(feature = "v8")]
use crate::include::v8_handle_base::{IndirectHandleBase, StackAllocated, no_checking_tag};
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::PersistentBase;
#[cfg(feature = "v8")]
use crate::include::v8_primitive::{BigInt, Boolean, Int32, Integer, Name, Number, Primitive, String, Symbol, Uint32};
#[cfg(feature = "v8")]
use crate::include::v8_primitive_object::StringObject;
#[cfg(feature = "v8")]
use crate::include::v8_promise::{Promise, PromiseResolver};
#[cfg(feature = "v8")]
use crate::include::v8_proxy::Proxy;
#[cfg(feature = "v8")]
use crate::include::v8_regexp::RegExp;
#[cfg(feature = "v8")]
use crate::include::v8_template::ObjectTemplate;
#[cfg(feature = "v8")]
use crate::include::v8_traced_handle::BasicTracedReference;
#[cfg(feature = "v8")]
use crate::include::v8_typed_array::{
    Float32Array, Float64Array, Int16Array, Int32Array, Int8Array, TypedArray, Uint16Array, Uint32Array, Uint8Array,
    Uint8ClampedArray,
};
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::{WasmMemoryObject, WasmModuleObject};
#[cfg(feature = "v8")]
use crate::src::api::api::to_local_empty;
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::WasmValueObject;
#[cfg(feature = "v8")]
use crate::src::execution::isolate;

/// *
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
impl rt::Destroy for HandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HandleScope) { HandleScope::destroy(this) }
}

#[cfg(feature = "v8")]
impl HandleScope {
    #[inline(always)]
    pub unsafe fn new(v8_isolate: *mut Isolate) -> Self {
        let mut this = Self {
            isolate: std::ptr::null_mut::<Isolate>(),
            prev_next: std::ptr::null_mut::<usize>(),
            prev_limit: std::ptr::null_mut::<usize>(),
        };
        Self::initialize(&raw mut this, v8_isolate);
        this
    }

    #[inline(always)]
    pub unsafe fn initialize(this: *mut Self, v8_isolate: *mut Isolate) {
        let current = Internals::get_handle_scope_data(v8_isolate);
        (*this).isolate = v8_isolate;
        (*this).prev_next = (*current).next;
        (*this).prev_limit = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
    }

    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).isolate.is_null() {
            return;
        }
        let current = Internals::get_handle_scope_data((*this).isolate);
        swap_ref::<*mut usize>(&raw mut (*current).next, &raw mut (*this).prev_next);
        (*current).level_ = (*current).level_.wrapping_sub(1);
        let mut limit = (*this).prev_next;
        if (*current).limit != (*this).prev_limit {
            (*current).limit = (*this).prev_limit;
            limit = (*this).prev_limit;
            Self::delete_extensions(this, (*this).isolate);
        }
    }

    #[inline(always)]
    pub unsafe fn create_handle(v8_isolate: *mut Isolate, value: usize) -> *mut usize {
        let data = Internals::get_handle_scope_data(v8_isolate);
        let mut result = (*data).next;
        if result == (*data).limit {
            result = Self::extend(v8_isolate);
        }
        // Update the current next field, set the value in the created handle,
        // and return the result.
        (*data).next = (result as usize).wrapping_add(size_of::<usize>()) as *mut usize;
        *result = value;
        result
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase<T> {
    pub base: IndirectHandleBase,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "v8")]
impl<T: Copy> LocalBase<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new(), _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn with_location(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::with_location(location), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_base<S: Copy>(other: LocalBase<S>) -> Self {
        Self { base: other.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn make(isolate: *mut Isolate, value: usize) -> Self {
        Self::with_location(HandleScope::create_handle(isolate, value))
    }

    #[inline(always)]
    pub unsafe fn make_ptr(isolate: *mut Isolate, that: *mut T) -> Self {
        if ValueHelper::is_empty::<T>(that) {
            return Self::new();
        }
        Self::make(isolate, ValueHelper::value_as_address::<T>(that))
    }

    #[inline(always)]
    pub unsafe fn from_slot(slot: *mut usize) -> Self { Self::with_location(slot) }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn from_repr(repr: *mut usize) -> Self { Self::with_location(repr) }
}

/// *
/// An object reference managed by the v8 garbage collector.
///
/// All objects returned from v8 have to be tracked by the garbage collector so
/// that it knows that the objects are still alive.  Also, because the garbage
/// collector may move objects, it is unsafe to point directly to an object.
/// Instead, all objects are stored in handles which are known by the garbage
/// collector and updated whenever an object moves.  Handles should always be
/// passed by value (except in cases like out-parameters) and they should never
/// be allocated on the heap.
///
/// There are two types of handles: local and persistent handles.
///
/// Local handles are light-weight and transient and typically used in local
/// operations.  They are managed by HandleScopes. That means that a HandleScope
/// must exist on the stack when they are created and that they are only valid
/// inside of the HandleScope active during their creation. For passing a local
/// handle to an outer HandleScope, an EscapableHandleScope and its escape()
/// method must be used.
///
/// Persistent handles can be used when storing objects across several
/// independent operations and have to be explicitly deallocated when they're no
/// longer used.
///
/// It is safe to extract the object stored in the handle by dereferencing the
/// handle (for instance, to extract the Object* from a Local<Object>); the value
/// will still be governed by a handle behind the scenes and the same rules apply
/// to these values as to their handles.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local<T> {
    pub base: LocalBase<T>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "v8")]
impl<T: Copy> Local<T> {
    /// *
    /// Default constructor: Returns an empty handle.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase::<T>::new(), _of: std::marker::PhantomData } }

    /// *
    /// Constructor for handling automatic up casting.
    /// Ex. Local<Object> can be passed when Local<Value> is expected but not
    /// the other way round.
    #[inline(always)]
    pub unsafe fn from_local_array_buffer(that: Local<ArrayBuffer>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<ArrayBuffer>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_shared_array_buffer(that: Local<SharedArrayBuffer>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<SharedArrayBuffer>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_data_view(that: Local<DataView>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<DataView>(that.base), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn from_local_float32_array(that: Local<Float32Array>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Float32Array>(that.base), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn from_local_float64_array(that: Local<Float64Array>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Float64Array>(that.base), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn from_local_int16_array(that: Local<Int16Array>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Int16Array>(that.base), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn from_local_int32_array(that: Local<Int32Array>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Int32Array>(that.base), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn from_local_int8_array(that: Local<Int8Array>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Int8Array>(that.base), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn from_local_uint16_array(that: Local<Uint16Array>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Uint16Array>(that.base), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn from_local_uint32_array(that: Local<Uint32Array>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Uint32Array>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_uint8_array(that: Local<Uint8Array>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Uint8Array>(that.base), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn from_local_uint8_clamped_array(that: Local<Uint8ClampedArray>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Uint8ClampedArray>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_array(that: Local<Array>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Array>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_bigint(that: Local<BigInt>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<BigInt>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_boolean(that: Local<Boolean>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Boolean>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_external(that: Local<External>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<External>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_integer(that: Local<Integer>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Integer>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_name(that: Local<Name>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Name>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_number(that: Local<Number>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Number>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_object(that: Local<Object>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Object>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_object_template(that: Local<ObjectTemplate>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<ObjectTemplate>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_primitive(that: Local<Primitive>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Primitive>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_promise_resolver(that: Local<PromiseResolver>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<PromiseResolver>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local(that: Local<String>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<String>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_symbol(that: Local<Symbol>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Symbol>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_function(that: Local<Function>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Function>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_map(that: Local<Map>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Map>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_promise(that: Local<Promise>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Promise>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_proxy(that: Local<Proxy>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Proxy>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_regexp(that: Local<RegExp>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<RegExp>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_set(that: Local<Set>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<Set>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_typed_array(that: Local<TypedArray>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<TypedArray>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_wasm_module_object(that: Local<WasmModuleObject>) -> Self {
        Self { base: LocalBase::<T>::from_local_base::<WasmModuleObject>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn arrow(this: *const Self) -> *mut T { IndirectHandleBase::value::<T>(&raw const (*this).base.base) }

    #[inline(always)]
    pub unsafe fn deref(this: *const Self) -> *mut T { Self::arrow(this) }

    // *
    // Checks whether two handles are equal or different.
    // They are equal iff they are both empty or they are both non-empty and the
    // objects to which they refer are physically equal.
    //
    // If both handles refer to JS objects, this is the same as strict
    // non-equality. For primitives, such as numbers or strings, a `false` return
    // value does not indicate that the values aren't equal in the JavaScript
    // sense. Use `Value::strict_equals()` to check primitives for equality.

    #[inline(always)]
    pub unsafe fn eq<S: Copy>(this: *const Self, that: *const Local<S>) -> bool {
        HandleHelper::equal_handles::<T, S>(*this, that)
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn eq_persistent_base(this: *const Self, that: *const PersistentBase<T>) -> bool {
        HandleHelper::equal_handles_persistent_base_local::<T>(*this, that)
    }

    #[inline(always)]
    pub unsafe fn ne(this: *const Self, that: *const Self) -> bool { !Self::eq::<T>(this, that) }

    /// *
    /// Cast a handle to a subclass, e.g. Local<Value> to Local<Object>.
    /// This is only valid if the handle actually refers to a value of the
    /// target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn cast_object(that: Local<Object>) -> Self {
        Self::with_other(LocalBase::<T>::from_local_base::<Object>(that.base))
    }

    #[inline(always)]
    pub unsafe fn cast(that: Local<Value>) -> Self {
        Self::with_other(LocalBase::<T>::from_local_base::<Value>(that.base))
    }

    #[inline(always)]
    pub unsafe fn cast_2(that: Self) -> Self { Self::with_other(that.base) }

    #[inline(always)]
    pub unsafe fn cast_data(that: Local<v8_data::Data>) -> Self {
        Self::with_other(LocalBase::<T>::from_local_base::<v8_data::Data>(that.base))
    }

    #[inline(always)]
    pub unsafe fn cast_primitive(that: Local<Primitive>) -> Self {
        Self::with_other(LocalBase::<T>::from_local_base::<Primitive>(that.base))
    }

    #[inline(always)]
    pub unsafe fn cast_name(that: Local<Name>) -> Self {
        Self::with_other(LocalBase::<T>::from_local_base::<Name>(that.base))
    }

    /// *
    /// Calling this is equivalent to Local<S>::Cast().
    /// In particular, this is only valid if the handle actually refers to a value
    /// of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn as_array_buffer(self) -> Local<ArrayBuffer>
    where
        Local<ArrayBuffer>: Cast<T>,
    {
        <Local<ArrayBuffer> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as__2(self) -> Self { Self::cast_2(self) }

    #[inline(always)]
    pub unsafe fn as_external(self) -> Local<External>
    where
        Local<External>: Cast<T>,
    {
        <Local<External> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_int32(self) -> Local<Int32>
    where
        Local<Int32>: Cast<T>,
    {
        <Local<Int32> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_integer(self) -> Local<Integer>
    where
        Local<Integer>: Cast<T>,
    {
        <Local<Integer> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_string(self) -> Local<String>
    where
        Local<String>: Cast<T>,
    {
        <Local<String> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_value(self) -> Local<Value>
    where
        Local<Value>: Cast<T>,
    {
        <Local<Value> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_(self) -> Local<Object>
    where
        Local<Object>: Cast<T>,
    {
        <Local<Object> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_symbol(self) -> Local<Symbol>
    where
        Local<Symbol>: Cast<T>,
    {
        <Local<Symbol> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_array(self) -> Local<Array>
    where
        Local<Array>: Cast<T>,
    {
        <Local<Array> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_data_view(self) -> Local<DataView>
    where
        Local<DataView>: Cast<T>,
    {
        <Local<DataView> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_date(self) -> Local<Date>
    where
        Local<Date>: Cast<T>,
    {
        <Local<Date> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_function(self) -> Local<Function>
    where
        Local<Function>: Cast<T>,
    {
        <Local<Function> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_map(self) -> Local<Map>
    where
        Local<Map>: Cast<T>,
    {
        <Local<Map> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_promise_resolver(self) -> Local<PromiseResolver>
    where
        Local<PromiseResolver>: Cast<T>,
    {
        <Local<PromiseResolver> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_promise(self) -> Local<Promise>
    where
        Local<Promise>: Cast<T>,
    {
        <Local<Promise> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_proxy(self) -> Local<Proxy>
    where
        Local<Proxy>: Cast<T>,
    {
        <Local<Proxy> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_regexp(self) -> Local<RegExp>
    where
        Local<RegExp>: Cast<T>,
    {
        <Local<RegExp> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_shared_array_buffer(self) -> Local<SharedArrayBuffer>
    where
        Local<SharedArrayBuffer>: Cast<T>,
    {
        <Local<SharedArrayBuffer> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_string_object(self) -> Local<StringObject>
    where
        Local<StringObject>: Cast<T>,
    {
        <Local<StringObject> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_typed_array(self) -> Local<TypedArray>
    where
        Local<TypedArray>: Cast<T>,
    {
        <Local<TypedArray> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_uint8_array(self) -> Local<Uint8Array>
    where
        Local<Uint8Array>: Cast<T>,
    {
        <Local<Uint8Array> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_wasm_memory_object(self) -> Local<WasmMemoryObject>
    where
        Local<WasmMemoryObject>: Cast<T>,
    {
        <Local<WasmMemoryObject> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_name(self) -> Local<Name>
    where
        Local<Name>: Cast<T>,
    {
        <Local<Name> as Cast<T>>::cast(self)
    }

    #[inline(always)]
    pub unsafe fn as_number(self) -> Local<Number>
    where
        Local<Number>: Cast<T>,
    {
        <Local<Number> as Cast<T>>::cast(self)
    }

    /// *
    /// Create a local handle for the content of another handle.
    /// The referee is kept alive by the local handle even when
    /// the original handle is destroyed/disposed.
    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn make(isolate: *mut Isolate, that: Self) -> Self {
        Self::make_ptr(isolate, IndirectHandleBase::value::<T>(&raw const that.base.base))
    }

    #[inline(always)]
    pub unsafe fn make_persistent_base(isolate: *mut Isolate, that: *const PersistentBase<T>) -> Self {
        Self::make_ptr(isolate, IndirectHandleBase::value::<T>(that as *const IndirectHandleBase))
    }

    #[inline(always)]
    pub unsafe fn make_basic_traced_reference(isolate: *mut Isolate, that: *const BasicTracedReference<T>) -> Self {
        Self::make_ptr(isolate, IndirectHandleBase::value::<T>(&raw const (*that).base.base))
    }

    #[inline]
    pub unsafe fn with_do_not_check(do_not_check: no_checking_tag) -> Self {
        let this = Self { base: LocalBase::<T>::new(), _of: std::marker::PhantomData };
        _ = StackAllocated::new(do_not_check);
        this
    }

    #[inline]
    pub unsafe fn with_other_local(other: Self, do_not_check: no_checking_tag) -> Self {
        let this = Self { base: other.base, _of: std::marker::PhantomData };
        _ = StackAllocated::new(do_not_check);
        this
    }

    #[inline(always)]
    pub unsafe fn with_other(other: LocalBase<T>) -> Self { Self { base: other, _of: std::marker::PhantomData } }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn from_repr(repr: *mut usize) -> Self { Self::with_other(LocalBase::<T>::from_repr(repr)) }

    #[inline(always)]
    pub unsafe fn from_slot(slot: *mut usize) -> Self { Self::with_other(LocalBase::<T>::from_slot(slot)) }

    #[inline(always)]
    pub unsafe fn make_ptr(isolate: *mut Isolate, that: *mut T) -> Self {
        Self::with_other(LocalBase::<T>::make_ptr(isolate, that))
    }

    /// Unsafe cast, should be avoided.
    #[inline(always)]
    pub unsafe fn unsafe_as<S: Copy>(this: *const Self) -> Local<S> {
        Local::<S>::with_other(LocalBase::<S>::from_local_base::<T>((*this).base))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> scope::New for Local<T> {
    #[inline(always)]
    unsafe fn new() -> Self { Local::<T>::new() }
}

#[cfg(feature = "v8")]
pub trait New_2<S>: Sized {
    unsafe fn new(that: Local<S>) -> Self;
}

#[cfg(feature = "cctest")]
pub trait New_4<S>: Sized {
    unsafe fn new(that: Local<S>) -> Self;
}

#[cfg(feature = "v8")]
pub trait New_3<S>: Sized {
    unsafe fn new(that: Local<S>) -> Self;
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<ArrayBuffer> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<ArrayBuffer>) -> Self { Local::<T>::from_local_array_buffer(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<SharedArrayBuffer> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<SharedArrayBuffer>) -> Self { Local::<T>::from_local_shared_array_buffer(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<DataView> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<DataView>) -> Self { Local::<T>::from_local_data_view(that) }
}

#[cfg(feature = "cctest")]
impl<T: Copy> New_4<Float32Array> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Float32Array>) -> Self { Local::<T>::from_local_float32_array(that) }
}

#[cfg(feature = "cctest")]
impl<T: Copy> New_4<Float64Array> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Float64Array>) -> Self { Local::<T>::from_local_float64_array(that) }
}

#[cfg(feature = "cctest")]
impl<T: Copy> New_4<Int16Array> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Int16Array>) -> Self { Local::<T>::from_local_int16_array(that) }
}

#[cfg(feature = "cctest")]
impl<T: Copy> New_4<Int32Array> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Int32Array>) -> Self { Local::<T>::from_local_int32_array(that) }
}

#[cfg(feature = "cctest")]
impl<T: Copy> New_3<Int8Array> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Int8Array>) -> Self { Local::<T>::from_local_int8_array(that) }
}

#[cfg(feature = "cctest")]
impl<T: Copy> New_4<Uint16Array> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Uint16Array>) -> Self { Local::<T>::from_local_uint16_array(that) }
}

#[cfg(feature = "cctest")]
impl<T: Copy> New_4<Uint32Array> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Uint32Array>) -> Self { Local::<T>::from_local_uint32_array(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_3<Uint8Array> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Uint8Array>) -> Self { Local::<T>::from_local_uint8_array(that) }
}

#[cfg(feature = "cctest")]
impl<T: Copy> New_3<Uint8ClampedArray> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Uint8ClampedArray>) -> Self { Local::<T>::from_local_uint8_clamped_array(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<Array> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Array>) -> Self { Local::<T>::from_local_array(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<Integer> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Integer>) -> Self { Local::<T>::from_local_integer(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<Number> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Number>) -> Self { Local::<T>::from_local_number(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<Object> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Object>) -> Self { Local::<T>::from_local_object(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<Primitive> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Primitive>) -> Self { Local::<T>::from_local_primitive(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<String> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<String>) -> Self { Local::<T>::from_local(that) }
}

#[cfg(feature = "v8")]
impl New_2<Date> for Local<Object> {
    #[inline(always)]
    unsafe fn new(that: Local<Date>) -> Self { Local::<Object>::from_local_date(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<Function> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Function>) -> Self { Local::<T>::from_local_function(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<Map> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Map>) -> Self { Local::<T>::from_local_map(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<Promise> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Promise>) -> Self { Local::<T>::from_local_promise(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<Proxy> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Proxy>) -> Self { Local::<T>::from_local_proxy(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<RegExp> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<RegExp>) -> Self { Local::<T>::from_local_regexp(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<Set> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<Set>) -> Self { Local::<T>::from_local_set(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<TypedArray> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<TypedArray>) -> Self { Local::<T>::from_local_typed_array(that) }
}

#[cfg(feature = "v8")]
impl New_2<WasmMemoryObject> for Local<Object> {
    #[inline(always)]
    unsafe fn new(that: Local<WasmMemoryObject>) -> Self { Local::<Object>::from_local_wasm_memory_object(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<WasmModuleObject> for Local<T> {
    #[inline(always)]
    unsafe fn new(that: Local<WasmModuleObject>) -> Self { Local::<T>::from_local_wasm_module_object(that) }
}

#[cfg(feature = "v8")]
impl New_2<WasmValueObject> for Local<Object> {
    #[inline(always)]
    unsafe fn new(that: Local<WasmValueObject>) -> Self { Local::<Object>::from_local_wasm_value_object(that) }
}

#[cfg(feature = "v8")]
pub trait Cast<S>: Sized {
    unsafe fn cast(that: Local<S>) -> Self;
}

#[cfg(feature = "v8")]
impl<T: Copy> Cast<Object> for Local<T> {
    #[inline(always)]
    unsafe fn cast(that: Local<Object>) -> Self { Local::<T>::cast_object(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Cast<Value> for Local<T> {
    #[inline(always)]
    unsafe fn cast(that: Local<Value>) -> Self { Local::<T>::cast(that) }
}

#[cfg(feature = "cctest")]
impl Cast<ArrayBufferBase> for Local<ArrayBuffer> {
    #[inline(always)]
    unsafe fn cast(that: Local<ArrayBufferBase>) -> Self { Local::<ArrayBuffer>::cast_array_buffer_base(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Cast<v8_data::Data> for Local<T> {
    #[inline(always)]
    unsafe fn cast(that: Local<v8_data::Data>) -> Self { Local::<T>::cast_data(that) }
}

#[cfg(feature = "testing")]
impl Cast<Integer> for Local<Int32> {
    #[inline(always)]
    unsafe fn cast(that: Local<Integer>) -> Self { Local::<Int32>::cast_integer(that) }
}

#[cfg(feature = "cctest")]
impl Cast<Number> for Local<Int32> {
    #[inline(always)]
    unsafe fn cast(that: Local<Number>) -> Self { Local::<Int32>::cast_number(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Cast<Primitive> for Local<T> {
    #[inline(always)]
    unsafe fn cast(that: Local<Primitive>) -> Self { Local::<T>::cast_primitive(that) }
}

#[cfg(feature = "unittests")]
impl Cast<Uint32> for Local<Number> {
    #[inline(always)]
    unsafe fn cast(that: Local<Uint32>) -> Self { Local::<Number>::cast_uint32(that) }
}

#[cfg(feature = "unittests")]
impl Cast<Map> for Local<Object> {
    #[inline(always)]
    unsafe fn cast(that: Local<Map>) -> Self { Local::<Object>::cast_map(that) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Cast<Name> for Local<T> {
    #[inline(always)]
    unsafe fn cast(that: Local<Name>) -> Self { Local::<T>::cast_name(that) }
}

#[cfg(feature = "cctest")]
impl Cast<String> for Local<Value> {
    #[inline(always)]
    unsafe fn cast(that: Local<String>) -> Self { Local::<Value>::cast_string(that) }
}

/// A local variant that is suitable for off-stack allocation.
/// Used internally by LocalVector<T>. Not to be used directly!
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalUnchecked<T> {
    pub base: Local<T>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "v8")]
impl<T: Copy> LocalUnchecked<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Local::<T>::with_do_not_check(StackAllocated::DO_NOT_CHECK), _of: std::marker::PhantomData }
    }

    /// Implicit conversion from Local.
    #[inline]
    pub unsafe fn from_local(other: Local<T>) -> Self {
        Self { base: Local::<T>::with_other_local(other, StackAllocated::DO_NOT_CHECK), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> scope::New for LocalUnchecked<T> {
    #[inline(always)]
    unsafe fn new() -> Self { LocalUnchecked::<T>::new() }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalVector<T> {
    pub backing: vector<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "v8")]
impl<T: Copy> LocalVector<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::destroy(&raw mut (*this).backing);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        VectorConstructTransaction<
            LocalUnchecked<T>,
            allocator<LocalUnchecked<T>>,
            vector<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
        >: rt::Destroy,
    {
        vector::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::construct_copy(
            &raw mut (*this).backing,
            &raw const (*p1).backing,
        );
    }

    #[inline]
    pub unsafe fn make_allocator(isolate: *mut Isolate) -> allocator<LocalUnchecked<T>> {
        rt::zeroed::<allocator<LocalUnchecked<T>>>()
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            backing: vector::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::with_a(Self::make_allocator(isolate)),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, n: usize)
    where
        VectorConstructTransaction<
            LocalUnchecked<T>,
            allocator<LocalUnchecked<T>>,
            vector<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
        >: rt::Destroy,
    {
        vector::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::construct_with_a(
            &raw mut (*this).backing,
            n,
            Self::make_allocator(isolate),
        );
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator<__wrap_iter<*mut LocalUnchecked<T>>, Local<T>> {
        WrappedIterator::<__wrap_iter<*mut LocalUnchecked<T>>, Local<T>>::new(vector::<
            LocalUnchecked<T>,
            allocator<LocalUnchecked<T>>,
        >::begin(&raw mut (*this).backing))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator<__wrap_iter<*mut LocalUnchecked<T>>, Local<T>> {
        WrappedIterator::<__wrap_iter<*mut LocalUnchecked<T>>, Local<T>>::new(vector::<
            LocalUnchecked<T>,
            allocator<LocalUnchecked<T>>,
        >::end(&raw mut (*this).backing))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        vector::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::size(&raw const (*this).backing)
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize)
    where
        __split_buffer<LocalUnchecked<T>>: rt::Destroy,
    {
        vector::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::reserve(&raw mut (*this).backing, n);
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, n: usize) -> *mut Local<T> {
        vector::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::index(&raw mut (*this).backing, n) as *mut Local<T>
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Local<T> {
        vector::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::data(&raw mut (*this).backing) as *mut Local<T>
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: Local<T>)
    where
        __split_buffer<LocalUnchecked<T>>: rt::Destroy,
    {
        vector::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::push_back_move_move(
            &raw mut (*this).backing,
            LocalUnchecked::<T>::from_local(x),
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for LocalVector<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LocalVector::<T>::destroy(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> ConstructCopy<*const LocalVector<T>, 0, (), (), (), (), (), (), (), (), (), (), 0> for LocalVector<T>
where
    VectorConstructTransaction<
        LocalUnchecked<T>,
        allocator<LocalUnchecked<T>>,
        vector<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { LocalVector::<T>::construct_copy(this, p1) }
}

#[cfg(feature = "v8")]
impl<T: Copy> rt::Destroy for LocalVector<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalVector<T>) { LocalVector::<T>::destroy(this) }
}

pub trait Size: Sized {
    unsafe fn size(this: *const Self) -> usize;
}

#[cfg(feature = "v8")]
impl<T: Copy> Size for LocalVector<T> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { LocalVector::<T>::size(this) }
}

pub trait Data<T, U>: Sized {
    unsafe fn data(this: T) -> U;
}

#[cfg(feature = "v8")]
impl<T: Copy> Data<*mut LocalVector<T>, *mut Local<T>> for LocalVector<T> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut Local<T> { LocalVector::<T>::data(this) }
}

/// *
/// A MaybeLocal<> is a wrapper around Local<> that enforces a check whether
/// the Local<> is empty before it can be used.
///
/// If an API method returns a MaybeLocal<>, the API method can potentially fail
/// either because an exception is thrown, or because an exception is pending,
/// e.g. because a previous API call threw an exception that hasn't been caught
/// yet, or because a TerminateExecution exception was thrown. In that case, an
/// empty MaybeLocal is returned.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal<T> {
    pub local: Local<T>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "v8")]
impl<T: Copy> MaybeLocal<T> {
    /// *
    /// Default constructor: Returns an empty handle.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local: Local::<T>::new(), _of: std::marker::PhantomData } }

    /// *
    /// Implicitly construct MaybeLocal from Local.
    #[inline(always)]
    pub unsafe fn from_local(that: Local<T>) -> Self { Self { local: that, _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn is_empty(self) -> bool { self.local.base.base.is_empty() }

    /// *
    /// Converts this MaybeLocal<> to a Local<>. If this MaybeLocal<> is empty,
    /// |false| is returned and |out| is assigned with nullptr.
    #[inline(always)]
    pub unsafe fn to_local(this: *const Self, out: *mut Local<T>) -> bool {
        *out = (*this).local;
        !(*this).is_empty()
    }

    #[inline(always)]
    pub unsafe fn to_local_2<S: Copy>(this: *const Self, out: *mut Local<S>) -> bool
    where
        Local<S>: New_2<T>,
    {
        *out = <Local<S> as New_2<T>>::new((*this).local);
        !(*this).is_empty()
    }

    /// *
    /// Converts this MaybeLocal<> to a Local<>. If this MaybeLocal<> is empty,
    /// V8 will crash the process.
    #[inline(always)]
    pub unsafe fn to_local_checked(this: *mut Self) -> Local<T> {
        if (*this).is_empty() {
            to_local_empty();
        }
        (*this).local
    }

    /// *
    /// Converts this MaybeLocal<> to a Local<>, using a default value if this
    /// MaybeLocal<> is empty.
    #[inline(always)]
    pub unsafe fn from_maybe(self, default_value: Local<T>) -> Local<T> {
        if self.is_empty() { default_value } else { self.local }
    }

    /// *
    /// Cast a handle to a subclass, e.g. MaybeLocal<Value> to MaybeLocal<Object>.
    /// This is only valid if the handle actually refers to a value of the target
    /// type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn cast(that: MaybeLocal<Value>) -> Self { Self::from_local(Local::<T>::cast(that.local)) }
}

#[cfg(feature = "v8")]
impl MaybeLocal<Value> {
    #[inline(always)]
    pub unsafe fn from_local_2<S: Copy>(that: Local<S>) -> Self
    where
        Local<Value>: New_2<S>,
    {
        Self { local: <Local<Value> as New_2<S>>::new(that), _of: std::marker::PhantomData }
    }

    /// *
    /// Implicitly up-cast MaybeLocal<S> to MaybeLocal<T> if T is a base of S.
    #[inline(always)]
    pub unsafe fn from_maybe_local<S: Copy>(that: MaybeLocal<S>) -> Self
    where
        Local<Value>: New_2<S>,
    {
        Self { local: <Local<Value> as New_2<S>>::new(that.local), _of: std::marker::PhantomData }
    }

    /// *
    /// Calling this is equivalent to MaybeLocal<S>::Cast().
    /// In particular, this is only valid if the handle actually refers to a value
    /// of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn as_<S: Copy>(self) -> MaybeLocal<S> { MaybeLocal::<S>::cast(self) }
}

pub trait New<T, S>: Sized {
    unsafe fn new(handle: T) -> Self;
}

#[cfg(feature = "v8")]
impl<T: Copy> New<Local<T>, T> for MaybeLocal<T> {
    #[inline(always)]
    unsafe fn new(that: Local<T>) -> Self { MaybeLocal::<T>::from_local(that) }
}

/// *
/// A HandleScope which first allocates a handle in the current scope
/// which will be later filled with the escape value.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapableHandleScopeBase {
    pub base: HandleScope,
    pub escape_slot: *mut usize,
}

#[cfg(feature = "v8")]
impl EscapableHandleScopeBase {
    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) { HandleScope::destroy(this as *mut HandleScope); }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapableHandleScope {
    pub base: EscapableHandleScopeBase,
}

#[cfg(feature = "v8")]
impl EscapableHandleScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        EscapableHandleScopeBase::construct(this as *mut EscapableHandleScopeBase, isolate);
    }

    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) { EscapableHandleScopeBase::destroy(this as *mut EscapableHandleScopeBase); }

    #[inline(always)]
    pub unsafe fn escape<T: Copy>(this: *mut Self, mut value: Local<T>) -> Local<T> {
        if value.base.base.is_empty() {
            return value;
        }
        Local::from_slot(EscapableHandleScopeBase::escape_slot(
            this as *mut EscapableHandleScopeBase,
            *IndirectHandleBase::slot_mut(&raw mut value.base.base),
        ))
    }
}

#[cfg(feature = "v8")]
impl rt::Destroy for EscapableHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapableHandleScope) { EscapableHandleScope::destroy(this) }
}

/// *
/// A SealHandleScope acts like a handle scope in which no handle allocations
/// are allowed. It can be useful for debugging handle leaks.
/// Handles can be allocated within inner normal HandleScopes.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SealHandleScope {
    pub i_isolate: *mut isolate::Isolate,
    pub prev_limit: *mut usize,
    pub prev_sealed_level: i32,
}

#[cfg(feature = "v8")]
impl rt::Destroy for SealHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SealHandleScope) { SealHandleScope::destroy(this) }
}
