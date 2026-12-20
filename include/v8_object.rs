// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-object.h

use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::name_provider::NameProvider;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_data::Data;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{CppHeapPointerTagRange, Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::PersistentBase;
use crate::include::v8_sandbox::read_cpp_heap_pointer_field;
use crate::include::v8_value::Value;
use crate::src::api::api::PropertyDescriptorPrivateData;

pub const EMBEDDER_DATA_TYPE_TAG_DEFAULT: u16 = 0;

/// A private symbol
///
/// This is an experimental feature. Use at your own risk.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Private {
    pub _empty: u8,
}

/// An instance of a Property Descriptor, see Ecma-262 6.2.4.
///
/// Properties in a descriptor are present or absent. If you do not set
/// `enumerable`, `configurable`, and `writable`, they are absent. If `value`,
/// `get`, or `set` are absent, but you must specify them in the constructor, use
/// empty handles.
///
/// Accessors `get` and `set` must be callable or undefined if they are present.
///
/// \note Only query properties if they are present, i.e., call `x()` only if
/// `has_x()` returns true.
///
/// \code
/// // var desc = {writable: false}
/// v8::PropertyDescriptor d(Local<Value>()), false);
/// d.value(); // error, value not set
/// if (d.has_writable()) {
///  d.writable(); // false
/// }
///
/// // var desc = {value: undefined}
/// v8::PropertyDescriptor d(v8::Undefined(isolate));
///
/// // var desc = {get: undefined}
/// v8::PropertyDescriptor d(v8::Undefined(isolate), Local<Value>()));
/// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor {
    pub private: *mut PropertyDescriptorPrivateData,
}

impl PropertyDescriptor {
    #[inline]
    pub unsafe fn get_private(this: *const Self) -> *mut PropertyDescriptorPrivateData { (*this).private }
}

impl rt::Destroy for PropertyDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyDescriptor) { PropertyDescriptor::destroy(this) }
}

/// PropertyAttribute.
pub type PropertyAttribute = u32;
/// None.
pub const NONE: PropertyAttribute = 0;
/// ReadOnly, i.e., not writable.
pub const READ_ONLY: PropertyAttribute = 1 << 0;
/// DontEnum, i.e., not enumerable.
pub const DONT_ENUM: PropertyAttribute = 1 << 1;
/// DontDelete, i.e., not configurable.
pub const DONT_DELETE: PropertyAttribute = 1 << 2;

/// Property filter bits. They can be or'ed to build a composite filter.
pub type PropertyFilter = u32;
pub const ALL_PROPERTIES: PropertyFilter = 0;
pub const ONLY_WRITABLE: PropertyFilter = 1;
pub const ONLY_ENUMERABLE: PropertyFilter = 2;
pub const ONLY_CONFIGURABLE: PropertyFilter = 4;
pub const SKIP_STRINGS: PropertyFilter = 8;
pub const SKIP_SYMBOLS: PropertyFilter = 16;

/// Options for marking whether callbacks may trigger JS-observable side effects.
/// Side-effect-free callbacks are allowlisted during debug evaluation with
/// throwOnSideEffect. It applies when calling a Function, FunctionTemplate,
/// or an Accessor callback. For Interceptors, please see
/// PropertyHandlerFlags's kHasNoSideEffect.
/// Callbacks that only cause side effects to the receiver are allowlisted if
/// invoked on receiver objects that are created within the same debug-evaluate
/// call, as these objects are temporary and the side effect does not escape.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SideEffectType {
    HasSideEffect,
    HasNoSideEffect,
    HasSideEffectToReceiver,
}

impl SideEffectType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::HasSideEffect as i32 || number > Self::HasSideEffectToReceiver as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(not(feature = "libv8.so"))]
/// Keys/Properties filter enums:
///
/// KeyCollectionMode limits the range of collected properties. OwnOnly limits
/// the collected properties to the given Object only. kIncludesPrototypes will
/// include all keys of the objects's prototype chain as well.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyCollectionMode {
    OwnOnly,
    IncludePrototypes,
}

#[cfg(not(feature = "libv8.so"))]
/// kIncludesIndices allows for integer indices to be collected, while
/// SkipIndices will exclude integer indices from being collected.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IndexFilter {
    IncludeIndices,
    SkipIndices,
}

#[cfg(not(feature = "libv8.so"))]
/// ConvertToString will convert integer indices to strings.
/// KeepNumbers will return numbers for integer indices.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyConversionMode {
    ConvertToString,
    KeepNumbers,
    NoNumbers,
}

#[cfg(not(feature = "libv8.so"))]
/// Integrity level for objects.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IntegrityLevel {
    Frozen,
    Sealed,
}

/// A JavaScript object (ECMA-262, 4.3.3)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object {
    pub _empty: u8,
}

/// Type information for a Wrappable object that got wrapped with
/// `v8::Object::Wrap()`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectWrapperTypeInfo {
    pub type_id: i16,
}

/// v8::Object::Wrappable serves as the base class for all C++ objects that can
/// be wrapped by a JavaScript object using `v8::Object::Wrap()`.
///
/// Note that v8::Object::Wrappable` inherits from `NameProvider` and provides
/// `get_wrapper_type_info` to allow subclasses to have smaller object sizes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectWrappable {
    pub base: NameProvider,
}

impl ObjectWrappable {
    #[inline]
    pub unsafe fn get_wrapper_type_info(this: *const Self) -> *const ObjectWrapperTypeInfo {
        std::ptr::null::<ObjectWrapperTypeInfo>()
    }

    #[inline]
    pub unsafe fn get_human_readable_name(this: *const Self) -> *const i8 { c"internal".as_ptr() }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectWrappableVtable {
    pub destroy: unsafe fn(*mut ObjectWrappable),
    pub delete: unsafe fn(*mut ObjectWrappable),
    pub get_human_readable_name: unsafe fn(*const ObjectWrappable) -> *const i8,
    pub get_wrapper_type_info: unsafe fn(*const ObjectWrappable) -> *const ObjectWrapperTypeInfo,
    pub trace: unsafe fn(*const ObjectWrappable, *mut Visitor),
}

impl Object {
    /// Same as above, but works for PersistentBase.
    #[inline(always)]
    pub unsafe fn internal_field_count_with_object(object: *const PersistentBase<Self>) -> i32 {
        Self::internal_field_count(IndirectHandleBase::value::<Self>(object as *const IndirectHandleBase))
    }

    /// Same as above, but works for PersistentBase.
    #[inline(always)]
    pub unsafe fn get_aligned_pointer_from_internal_field_object(
        object: *const PersistentBase<Self>,
        index: i32,
        tag: u16,
    ) -> *mut rt::c_void {
        Self::get_aligned_pointer_from_internal_field(
            IndirectHandleBase::value::<Self>(object as *const IndirectHandleBase),
            index,
            tag,
        )
    }
}

impl ObjectWrappable {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: NameProvider::new() };
        this.base.vptr = rt::table!(OBJECT_WRAPPABLE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameProvider::destroy(this as *mut NameProvider); }
}

#[cfg(not(feature = "libv8.so"))]
pub static OBJECT_WRAPPABLE_VTABLE: rt::Const<(rt::VTable<ObjectWrappableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectWrappableVtable {
        destroy: ObjectWrappable::destroy,
        delete: |p0| unsafe {
            ObjectWrappable::destroy(p0);
            GarbageCollected::<ObjectWrappable>::operator_delete(p0 as *mut rt::c_void);
        },
        get_human_readable_name: ObjectWrappable::get_human_readable_name,
        get_wrapper_type_info: ObjectWrappable::get_wrapper_type_info,
        trace: ObjectWrappable::trace,
    },
},));

impl Object {
    // --- Implementation ---

    /// Gets the data from an internal field.
    /// To cast the return value into v8::Value subtypes, it needs to be
    /// casted to a v8::Value first. For example, to cast it into v8::External:
    ///
    /// object->get_internal_field(index).As<v8::Value>().As<v8::External>();
    ///
    /// The embedder should make sure that the internal field being retrieved
    /// using this method has already been set with set_internal_field() before.
    #[inline(always)]
    pub unsafe fn get_internal_field(this: *mut Self, index: i32) -> Local<Data> {
        let obj = ValueHelper::value_as_address::<Self>(this);
        // Fast path: If the object is a plain JSObject, which is the common case, we
        // know where to find the internal fields and can return the value directly.
        let instance_type = Internals::get_instance_type(obj);
        if Internals::can_have_internal_field(instance_type) {
            let offset = Internals::JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_HEADER_SIZE
                .wrapping_add(Internals::EMBEDDER_DATA_SLOT_SIZE.wrapping_mul(index));
            // The tagged payload lives in the low TAGGED_SIZE half of the slot (at
            // TAGGED_PAYLOAD_OFFSET == 0). Read it as a 32-bit field so the correct half
            // is picked on both little and big endian targets. A full width read plus
            // truncation would return the CppHeap pointer half on big endian.
            let compressed = Internals::read_raw_field::<u32>(obj, offset);
            let value = Internals::decompress_tagged_field(obj, compressed);
            let isolate = Internals::get_current_isolate();
            return Local::<Data>::make_usize(isolate, value);
        }
        Self::slow_get_internal_field(this, index)
    }

    #[inline(always)]
    pub unsafe fn get_aligned_pointer_from_internal_field_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        index: i32,
        tag: u16,
    ) -> *mut rt::c_void {
        Self::slow_get_aligned_pointer_from_internal_field_isolate(this, isolate, index, tag)
    }

    /// Gets a 2-byte-aligned native pointer from an internal field. This field
    /// must have been set by set_aligned_pointer_in_internal_field, everything else
    /// leads to undefined behavior.
    #[inline(always)]
    pub unsafe fn get_aligned_pointer_from_internal_field(this: *mut Self, index: i32, tag: u16) -> *mut rt::c_void {
        Self::slow_get_aligned_pointer_from_internal_field(this, index, tag)
    }

    /// Unwraps a JS wrapper object.
    ///
    /// \param tag The tag for retrieving the wrappable instance. Must match the
    /// tag that has been used for a previous `Wrap()` operation.
    /// \param isolate The Isolate for the `wrapper` object.
    /// \param wrapper The JS wrapper object that should be unwrapped.
    /// \returns the C++ wrappable instance, or nullptr if the JS object has never
    /// been wrapped.
    #[inline(always)]
    pub unsafe fn unwrap_2<T: Copy, const TAG: u16>(isolate: *mut Isolate, wrapper: *const Local<Self>) -> *mut T {
        let tag_range = CppHeapPointerTagRange::with_last(TAG, TAG);
        let obj = ValueHelper::value_as_address::<Self>(Local::<Self>::deref(wrapper));
        read_cpp_heap_pointer_field::<T>(isolate, obj, Internals::JS_OBJECT_HEADER_SIZE, tag_range)
    }

    #[inline(always)]
    pub unsafe fn unwrap<T: Copy, const TAG: u16>(isolate: *mut Isolate, wrapper: *const Local<Self>) -> *mut T {
        let tag_range = CppHeapPointerTagRange::with_last(TAG, TAG);
        let obj = ValueHelper::value_as_address::<Self>(Local::<Self>::deref(wrapper));
        read_cpp_heap_pointer_field::<T>(isolate, obj, Internals::JS_OBJECT_HEADER_SIZE, tag_range)
    }

    /// Wraps a JS wrapper with a C++ instance.
    ///
    /// \param tag The pointer tag that should be used for storing this object.
    /// Future `Unwrap()` operations must provide a matching tag.
    /// \param isolate The Isolate for the `wrapper` object.
    /// \param wrapper The JS wrapper object.
    /// \param wrappable The C++ object instance that is wrapped by the JS object.
    #[inline(always)]
    pub unsafe fn wrap<const TAG: u16>(
        isolate: *mut Isolate,
        wrapper: *const Local<Self>,
        wrappable: *mut ObjectWrappable,
    ) {
        let obj = ValueHelper::value_as_address::<Self>(Local::<Self>::deref(wrapper));
        Self::wrap_usize(isolate, obj, TAG, wrappable as *mut rt::c_void);
    }

    #[inline(always)]
    pub unsafe fn cast(value: *mut Value) -> *mut Self { value as *mut Self }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_object.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
