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
use crate::include::v8_internal::{Internals, TagRange, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::PersistentBase;
use crate::include::v8_sandbox::ReadCppHeapPointerField;
use crate::include::v8_value::Value;
use crate::src::api::api::PropertyDescriptor_PrivateData;

pub const kEmbedderDataTypeTagDefault: u16 = 0;

/// *
/// A private symbol
///
/// This is an experimental feature. Use at your own risk.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Private {
    pub _empty: u8,
}

/// *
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
    pub private_: *mut PropertyDescriptor_PrivateData,
}

impl rt::Destroy for PropertyDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyDescriptor) { PropertyDescriptor::dtor(this) }
}

impl PropertyDescriptor {
    #[inline]
    pub unsafe fn get_private(this: *const Self) -> *mut PropertyDescriptor_PrivateData { (*this).private_ }
}

/// *
/// PropertyAttribute.
pub type PropertyAttribute = u32;
/// * None. *
pub const None_: PropertyAttribute = 0;
/// * ReadOnly, i.e., not writable. *
pub const ReadOnly: PropertyAttribute = 1 << 0;
/// * DontEnum, i.e., not enumerable. *
pub const DontEnum: PropertyAttribute = 1 << 1;
/// * DontDelete, i.e., not configurable. *
pub const DontDelete: PropertyAttribute = 1 << 2;

/// *
/// Property filter bits. They can be or'ed to build a composite filter.
pub type PropertyFilter = u32;
pub const ALL_PROPERTIES: PropertyFilter = 0;
pub const ONLY_WRITABLE: PropertyFilter = 1;
pub const ONLY_ENUMERABLE: PropertyFilter = 2;
pub const ONLY_CONFIGURABLE: PropertyFilter = 4;
pub const SKIP_STRINGS: PropertyFilter = 8;
pub const SKIP_SYMBOLS: PropertyFilter = 16;

/// *
/// Options for marking whether callbacks may trigger JS-observable side effects.
/// Side-effect-free callbacks are allowlisted during debug evaluation with
/// throwOnSideEffect. It applies when calling a Function, FunctionTemplate,
/// or an Accessor callback. For Interceptors, please see
/// PropertyHandlerFlags's kHasNoSideEffect.
/// Callbacks that only cause side effects to the receiver are allowlisted if
/// invoked on receiver objects that are created within the same debug-evaluate
/// call, as these objects are temporary and the side effect does not escape.
pub type SideEffectType = i32;
pub mod side_effect_type {
    pub const kHasSideEffect: i32 = 0;
    pub const kHasNoSideEffect: i32 = 1;
    pub const kHasSideEffectToReceiver: i32 = 2;
}

/// *
/// Keys/Properties filter enums:
///
/// KeyCollectionMode limits the range of collected properties. kOwnOnly limits
/// the collected properties to the given Object only. kIncludesPrototypes will
/// include all keys of the objects's prototype chain as well.
pub type KeyCollectionMode = i32;
pub mod key_collection_mode {
    pub const kOwnOnly: i32 = 0;
    pub const kIncludePrototypes: i32 = 1;
}

/// *
/// kIncludesIndices allows for integer indices to be collected, while
/// kSkipIndices will exclude integer indices from being collected.
pub type IndexFilter = i32;
pub mod index_filter {
    pub const kIncludeIndices: i32 = 0;
    pub const kSkipIndices: i32 = 1;
}

/// *
/// kConvertToString will convert integer indices to strings.
/// kKeepNumbers will return numbers for integer indices.
pub type KeyConversionMode = i32;
pub mod key_conversion_mode {
    pub const kConvertToString: i32 = 0;
    pub const kKeepNumbers: i32 = 1;
    pub const kNoNumbers: i32 = 2;
}

/// *
/// Integrity level for objects.
pub type IntegrityLevel = i32;
pub mod integrity_level {
    pub const kFrozen: i32 = 0;
    pub const kSealed: i32 = 1;
}

/// *
/// A JavaScript object (ECMA-262, 4.3.3)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object {
    pub _empty: u8,
}

impl Object {
    /// * Same as above, but works for PersistentBase.
    #[inline(always)]
    pub unsafe fn InternalFieldCount_PersistentBase_Object_ref(object: *const PersistentBase<Self>) -> i32 {
        Self::InternalFieldCount(IndirectHandleBase::value::<Self>(object as *const IndirectHandleBase))
    }

    /// * Same as above, but works for PersistentBase.
    #[inline(always)]
    pub unsafe fn GetAlignedPointerFromInternalField_PersistentBase_Object_ref(
        object: *const PersistentBase<Self>,
        index: i32,
        tag: u16,
    ) -> *mut rt::c_void {
        Self::GetAlignedPointerFromInternalField(
            IndirectHandleBase::value::<Self>(object as *const IndirectHandleBase),
            index,
            tag,
        )
    }
}

/// Type information for a Wrappable object that got wrapped with
/// `v8::Object::Wrap()`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object_WrapperTypeInfo {
    pub type_id: i16,
}

/// v8::Object::Wrappable serves as the base class for all C++ objects that can
/// be wrapped by a JavaScript object using `v8::Object::Wrap()`.
///
/// Note that v8::Object::Wrappable` inherits from `NameProvider` and provides
/// `GetWrapperTypeInfo` to allow subclasses to have smaller object sizes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object_Wrappable {
    pub base: NameProvider,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object_Wrappable_vtable {
    pub destroy: unsafe fn(*mut Object_Wrappable),
    pub delete: unsafe fn(*mut Object_Wrappable),
    pub GetHumanReadableName: unsafe fn(*const Object_Wrappable) -> *const i8,
    pub GetWrapperTypeInfo: unsafe fn(*const Object_Wrappable) -> *const Object_WrapperTypeInfo,
    pub Trace: unsafe fn(*const Object_Wrappable, *mut Visitor),
}

pub static Object_Wrappable_VTABLE: rt::Const<(rt::VTable<Object_Wrappable_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Object_Wrappable_vtable {
        destroy: Object_Wrappable::dtor,
        delete: |p0| unsafe {
            Object_Wrappable::dtor(p0);
            GarbageCollected::<Object_Wrappable>::op_delete(p0 as *mut rt::c_void);
        },
        GetHumanReadableName: Object_Wrappable::GetHumanReadableName,
        GetWrapperTypeInfo: Object_Wrappable::GetWrapperTypeInfo,
        Trace: Object_Wrappable::Trace,
    },
},));

impl Object_Wrappable {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: NameProvider::new() };
        this.base.vptr = &raw const Object_Wrappable_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameProvider::dtor(this as *mut NameProvider); }

    #[inline]
    pub unsafe fn GetWrapperTypeInfo(this: *const Self) -> *const Object_WrapperTypeInfo {
        std::ptr::null::<Object_WrapperTypeInfo>()
    }

    #[inline]
    pub unsafe fn GetHumanReadableName(this: *const Self) -> *const i8 { c"internal".as_ptr() }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {}
}

impl Object {
    // --- Implementation ---

    /// *
    /// Gets the data from an internal field.
    /// To cast the return value into v8::Value subtypes, it needs to be
    /// casted to a v8::Value first. For example, to cast it into v8::External:
    ///
    /// object->GetInternalField(index).As<v8::Value>().As<v8::External>();
    ///
    /// The embedder should make sure that the internal field being retrieved
    /// using this method has already been set with SetInternalField() before.
    #[inline(always)]
    pub unsafe fn GetInternalField(this: *mut Self, index: i32) -> Local<Data> {
        let obj = ValueHelper::ValueAsAddress::<Self>(this);
        // Fast path: If the object is a plain JSObject, which is the common case, we
        // know where to find the internal fields and can return the value directly.
        let instance_type = Internals::GetInstanceType(obj);
        if Internals::CanHaveInternalField(instance_type) {
            let offset = Internals::kJSAPIObjectWithEmbedderSlotsHeaderSize
                .wrapping_add(Internals::kEmbedderDataSlotSize.wrapping_mul(index));
            // The tagged payload lives in the low kTaggedSize half of the slot (at
            // kTaggedPayloadOffset == 0). Read it as a 32-bit field so the correct half
            // is picked on both little and big endian targets. A full width read plus
            // truncation would return the CppHeap pointer half on big endian.
            let compressed = Internals::ReadRawField::<u32>(obj, offset);
            let value = Internals::DecompressTaggedField(obj, compressed);
            let isolate = Internals::GetCurrentIsolate();
            return Local::<Data>::New_usize(isolate, value);
        }
        Self::SlowGetInternalField(this, index)
    }

    #[inline(always)]
    pub unsafe fn GetAlignedPointerFromInternalField_Isolate_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        index: i32,
        tag: u16,
    ) -> *mut rt::c_void {
        Self::SlowGetAlignedPointerFromInternalField_Isolate_ptr(this, isolate, index, tag)
    }

    /// *
    /// Gets a 2-byte-aligned native pointer from an internal field. This field
    /// must have been set by SetAlignedPointerInInternalField, everything else
    /// leads to undefined behavior.
    #[inline(always)]
    pub unsafe fn GetAlignedPointerFromInternalField(this: *mut Self, index: i32, tag: u16) -> *mut rt::c_void {
        Self::SlowGetAlignedPointerFromInternalField(this, index, tag)
    }

    /// *
    /// Unwraps a JS wrapper object.
    ///
    /// \param tag The tag for retrieving the wrappable instance. Must match the
    /// tag that has been used for a previous `Wrap()` operation.
    /// \param isolate The Isolate for the `wrapper` object.
    /// \param wrapper The JS wrapper object that should be unwrapped.
    /// \returns the C++ wrappable instance, or nullptr if the JS object has never
    /// been wrapped.
    #[inline(always)]
    pub unsafe fn Unwrap<T: Copy, const TAG: u16>(isolate: *mut Isolate, wrapper: *const Local<Self>) -> *mut T {
        let tag_range = TagRange::new_T(TAG, TAG);
        let obj = ValueHelper::ValueAsAddress::<Self>(Local::<Self>::op_deref(wrapper));
        ReadCppHeapPointerField::<T>(isolate, obj, Internals::kJSObjectHeaderSize, tag_range)
    }

    /// *
    /// Wraps a JS wrapper with a C++ instance.
    ///
    /// \param tag The pointer tag that should be used for storing this object.
    /// Future `Unwrap()` operations must provide a matching tag.
    /// \param isolate The Isolate for the `wrapper` object.
    /// \param wrapper The JS wrapper object.
    /// \param wrappable The C++ object instance that is wrapped by the JS object.
    #[inline(always)]
    pub unsafe fn Wrap_Local_Object_ref<const TAG: u16>(
        isolate: *mut Isolate,
        wrapper: *const Local<Self>,
        wrappable: *mut Object_Wrappable,
    ) {
        let obj = ValueHelper::ValueAsAddress::<Self>(Local::<Self>::op_deref(wrapper));
        Self::Wrap(isolate, obj, TAG, wrappable as *mut rt::c_void);
    }

    #[inline(always)]
    pub unsafe fn Cast(value: *mut Value) -> *mut Self { value as *mut Self }
}
