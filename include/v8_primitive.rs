// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-primitive.h

use crate::include::v8_data::Data;
use crate::include::v8_internal::{Internals, TagRange, ValueHelper, kApiSystemPointerSize, kNullAddress};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_sandbox::{ReadCppHeapPointerField, cpp_heap_pointer_tag};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;

/// *
/// The superclass of primitive values.  See ECMA-262 4.3.2.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Primitive {
    pub _empty: u8,
}

/// *
/// A primitive boolean value (ECMA-262, 4.3.14).  Either the true
/// or false value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Boolean {
    pub _empty: u8,
}

/// *
/// An array to hold Primitive values. This is used by the embedder to
/// pass host defined options to the ScriptOptions during compilation.
///
/// This is passed back to the embedder as part of
/// HostImportModuleDynamicallyCallback for module loading.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveArray {
    pub _empty: u8,
}

/// *
/// A superclass for symbols and strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Name {
    pub _empty: u8,
}

/// *
/// A flag describing different modes of string creation.
///
/// Aside from performance implications there are no differences between the two
/// creation modes.
pub type NewStringType = i32;
pub mod new_string_type {
    /// *
    /// Create a new string, always allocating new storage memory.
    pub const kNormal: i32 = 0;
    /// *
    /// Acts as a hint that the string should be created in the
    /// old generation heap space and be deduplicated if an identical string
    /// already exists.
    pub const kInternalized: i32 = 1;
}

/// *
/// A JavaScript string value (ECMA-262, 4.3.17).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct String_ {
    pub _empty: u8,
}

impl String_ {
    pub const kMaxLength: i32 = if kApiSystemPointerSize == 4 { (1 << 28) - 16 } else { (1 << 29) - 24 };
}

pub type String__Encoding = u32;
impl String_ {
    pub const UNKNOWN_ENCODING: String__Encoding = 1;
    pub const TWO_BYTE_ENCODING: String__Encoding = 0;
    pub const ONE_BYTE_ENCODING: String__Encoding = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteFlags {
    pub _empty: u8,
}

pub type String__WriteFlags_Enum = u32;
impl String__WriteFlags {
    pub const kNone: String__WriteFlags_Enum = 0;
    /// Indicates that the output string should be null-terminated. In that
    /// case, the output buffer must include sufficient space for the
    /// additional null character.
    pub const kNullTerminate: String__WriteFlags_Enum = 1;
    /// Used by WriteUtf8 to replace orphan surrogate code units with the
    /// unicode replacement character. Needs to be set to guarantee valid UTF-8
    /// output.
    pub const kReplaceInvalidUtf8: String__WriteFlags_Enum = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__ExternalStringResourceBase_vtable {
    pub destroy: unsafe fn(*mut String__ExternalStringResourceBase),
    pub delete: unsafe fn(*mut String__ExternalStringResourceBase),
    pub IsCacheable: unsafe fn(*const String__ExternalStringResourceBase) -> bool,
    pub Unaccount: unsafe fn(*mut String__ExternalStringResourceBase, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const String__ExternalStringResourceBase) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const String__ExternalStringResourceBase,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut String__ExternalStringResourceBase),
    pub Lock: unsafe fn(*const String__ExternalStringResourceBase),
    pub Unlock: unsafe fn(*const String__ExternalStringResourceBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__ExternalStringResourceBase {
    pub vptr: *const rt::Table,
}

pub static String__ExternalStringResourceBase_VTABLE: rt::Const<(
    rt::VTable<String__ExternalStringResourceBase_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: String__ExternalStringResourceBase_vtable {
        destroy: String__ExternalStringResourceBase::dtor,
        delete: |p0| unsafe {
            String__ExternalStringResourceBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsCacheable: String__ExternalStringResourceBase::IsCacheable,
        Unaccount: String__ExternalStringResourceBase::Unaccount,
        EstimateMemoryUsage: String__ExternalStringResourceBase::EstimateMemoryUsage,
        EstimateSharedMemoryUsage: String__ExternalStringResourceBase::EstimateSharedMemoryUsage,
        Dispose: String__ExternalStringResourceBase::Dispose,
        Lock: String__ExternalStringResourceBase::Lock,
        Unlock: String__ExternalStringResourceBase::Unlock,
    },
},));

impl String__ExternalStringResourceBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// *
    /// If a string is cacheable, the value returned by
    /// ExternalStringResource::data() may be cached, otherwise it is not
    /// expected to be stable beyond the current top-level task.
    #[inline]
    pub unsafe fn IsCacheable(this: *const Self) -> bool { true }

    /// *
    /// Internally V8 will call this Unaccount method when the external string
    /// resource should be unaccounted for. This method can be overridden in
    /// subclasses to control how allocated external bytes are accounted.
    ///
    /// Implementations must not allocate on the V8 heap, trigger garbage
    /// collection, or execute JavaScript.
    #[inline]
    pub unsafe fn Unaccount(this: *mut Self, isolate: *mut Isolate) {}

    /// *
    /// Returns an estimate of the memory occupied by this external string, to be
    /// used by V8 when producing a heap snapshot. If this function returns
    /// kDefaultMemoryEstimate, then V8 will estimate the external size based on
    /// the string length. This function should return only memory that is
    /// uniquely owned by this resource. If the resource has shared ownership of
    /// a secondary allocation, it can report that memory by implementing
    /// EstimateSharedMemoryUsage.
    #[inline]
    pub unsafe fn EstimateMemoryUsage(this: *const Self) -> usize { Self::kDefaultMemoryEstimate }

    pub const kDefaultMemoryEstimate: usize = usize::MAX;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__ExternalStringResourceBase_SharedMemoryUsageRecorder_vtable {
    pub RecordSharedMemoryUsage:
        unsafe fn(*mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder, *const rt::c_void, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__ExternalStringResourceBase_SharedMemoryUsageRecorder {
    pub vptr: *const rt::Table,
}

pub static String__ExternalStringResourceBase_SharedMemoryUsageRecorder_VTABLE: rt::Const<(
    rt::VTable<String__ExternalStringResourceBase_SharedMemoryUsageRecorder_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: String__ExternalStringResourceBase_SharedMemoryUsageRecorder_vtable {
        RecordSharedMemoryUsage: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl String__ExternalStringResourceBase_SharedMemoryUsageRecorder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const String__ExternalStringResourceBase_SharedMemoryUsageRecorder_VTABLE.0.0.slots
                as *const rt::Table,
        }
    }
}

impl String__ExternalStringResourceBase {
    /// *
    /// Estimates memory that this string resource may share with other string
    /// resources, to be used by V8 when producing a heap snapshot.
    #[inline]
    pub unsafe fn EstimateSharedMemoryUsage(
        this: *const Self,
        recorder: *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ) {
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const String__ExternalStringResourceBase_VTABLE.0.0.slots as *const rt::Table }
    }

    /// *
    /// Internally V8 will call this Dispose method when the external string
    /// resource is no longer needed. The default implementation will use the
    /// delete operator. This method can be overridden in subclasses to
    /// control how allocated external string resources are disposed.
    ///
    /// Implementations must not allocate on the V8 heap, trigger garbage
    /// collection, or execute JavaScript.
    #[inline]
    pub unsafe fn Dispose(this: *mut Self) {
        if !this.is_null() {
            ((**(this as *const *const String__ExternalStringResourceBase_vtable)).delete)(this);
        }
    }

    /// *
    /// For a non-cacheable string, the value returned by
    /// |ExternalStringResource::data()| has to be stable between |Lock()| and
    /// |Unlock()|, that is the string must behave as is |IsCacheable()| returned
    /// true.
    ///
    /// These two functions must be thread-safe, and can be called from anywhere.
    /// They also must handle lock depth, in the sense that each can be called
    /// several times, from different threads, and unlocking should only happen
    /// when the balance of Lock() and Unlock() calls is 0.
    #[inline]
    pub unsafe fn Lock(this: *const Self) {}

    /// *
    /// Unlocks the string.
    #[inline]
    pub unsafe fn Unlock(this: *const Self) {}
}

/// *
/// An ExternalStringResource is a wrapper around a two-byte string
/// buffer that resides outside V8's heap. Implement an
/// ExternalStringResource to manage the life cycle of the underlying
/// buffer.  Note that the string data must be immutable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__ExternalStringResource {
    pub base: String__ExternalStringResourceBase,
    pub cached_data_: *const u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__ExternalStringResource_vtable {
    pub destroy: unsafe fn(*mut String__ExternalStringResource),
    pub delete: unsafe fn(*mut String__ExternalStringResource),
    pub IsCacheable: unsafe fn(*const String__ExternalStringResource) -> bool,
    pub Unaccount: unsafe fn(*mut String__ExternalStringResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const String__ExternalStringResource) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const String__ExternalStringResource,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut String__ExternalStringResource),
    pub Lock: unsafe fn(*const String__ExternalStringResource),
    pub Unlock: unsafe fn(*const String__ExternalStringResource),
    pub data: unsafe fn(*const String__ExternalStringResource) -> *const u16,
    pub length: unsafe fn(*const String__ExternalStringResource) -> usize,
}

pub static String__ExternalStringResource_VTABLE: rt::Const<(rt::VTable<String__ExternalStringResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: String__ExternalStringResource_vtable {
            destroy: String__ExternalStringResource::dtor,
            delete: |p0| unsafe {
                String__ExternalStringResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: |p0| rt::pure_virtual(),
            length: |p0| rt::pure_virtual(),
        },
    },));

impl String__ExternalStringResource {
    /// *
    /// Override the destructor to manage the life cycle of the underlying
    /// buffer.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalStringResourceBase::dtor(this as *mut String__ExternalStringResourceBase);
    }

    /// *
    /// Returns the cached data from the underlying buffer. This method can be
    /// called only for cacheable resources (i.e. IsCacheable() == true) and only
    /// after UpdateDataCache() was called.
    #[inline]
    pub unsafe fn cached_data(this: *const Self) -> *const u16 {
        Self::CheckCachedDataInvariants(this);
        (*this).cached_data_
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: String__ExternalStringResourceBase::new(), cached_data_: std::ptr::null::<u16>() };
        this.base.vptr = &raw const String__ExternalStringResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

// *
// An ExternalOneByteStringResource is a wrapper around an one-byte
// string buffer that resides outside V8's heap. Implement an
// ExternalOneByteStringResource to manage the life cycle of the
// underlying buffer.  Note that the string data must be immutable
// and that the data must be Latin-1 and not UTF-8, which would require
// special treatment internally in the engine and do not allow efficient
// indexing.  Use String::New or convert to 16 bit data for non-Latin1.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__ExternalOneByteStringResource {
    pub base: String__ExternalStringResourceBase,
    pub cached_data_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__ExternalOneByteStringResource_vtable {
    pub destroy: unsafe fn(*mut String__ExternalOneByteStringResource),
    pub delete: unsafe fn(*mut String__ExternalOneByteStringResource),
    pub IsCacheable: unsafe fn(*const String__ExternalOneByteStringResource) -> bool,
    pub Unaccount: unsafe fn(*mut String__ExternalOneByteStringResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const String__ExternalOneByteStringResource) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const String__ExternalOneByteStringResource,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut String__ExternalOneByteStringResource),
    pub Lock: unsafe fn(*const String__ExternalOneByteStringResource),
    pub Unlock: unsafe fn(*const String__ExternalOneByteStringResource),
    pub data: unsafe fn(*const String__ExternalOneByteStringResource) -> *const i8,
    pub length: unsafe fn(*const String__ExternalOneByteStringResource) -> usize,
}

pub static String__ExternalOneByteStringResource_VTABLE: rt::Const<(
    rt::VTable<String__ExternalOneByteStringResource_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: String__ExternalOneByteStringResource_vtable {
        destroy: String__ExternalOneByteStringResource::dtor,
        delete: |p0| unsafe {
            String__ExternalOneByteStringResource::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsCacheable: |p0| unsafe {
            String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
        },
        Unaccount: |p0, p1| unsafe {
            String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
        },
        EstimateMemoryUsage: |p0| unsafe {
            String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
        },
        EstimateSharedMemoryUsage: |p0, p1| unsafe {
            String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                p0 as *const String__ExternalStringResourceBase,
                p1,
            )
        },
        Dispose: |p0| unsafe {
            String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
        },
        Lock: |p0| unsafe { String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase) },
        Unlock: |p0| unsafe {
            String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
        },
        data: |p0| rt::pure_virtual(),
        length: |p0| rt::pure_virtual(),
    },
},));

impl String__ExternalOneByteStringResource {
    /// *
    /// Override the destructor to manage the life cycle of the underlying
    /// buffer.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalStringResourceBase::dtor(this as *mut String__ExternalStringResourceBase);
    }

    /// *
    /// Returns the cached data from the underlying buffer. If the resource is
    /// uncacheable or if UpdateDataCache() was not called before, it has
    /// undefined behaviour.
    #[inline]
    pub unsafe fn cached_data(this: *const Self) -> *const i8 {
        Self::CheckCachedDataInvariants(this);
        (*this).cached_data_
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: String__ExternalStringResourceBase::new(), cached_data_: std::ptr::null::<i8>() };
        this.base.vptr = &raw const String__ExternalOneByteStringResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl String_ {
    #[inline(always)]
    pub unsafe fn Cast(data: *mut Data) -> *mut Self { data as *mut Self }

    /// *
    /// Allocates a new string from a UTF-8 literal. This is equivalent to calling
    /// String::NewFromUtf(isolate, "...").ToLocalChecked(), but without the check
    /// overhead.
    ///
    /// When called on a string literal containing '\0', the inferred length is the
    /// length of the input array minus 1 (for the final '\0') and not the value
    /// returned by strlen.
    #[inline]
    pub unsafe fn NewFromUtf8Literal_i8_array_ref<const N: usize, const N_2: i32>(
        isolate: *mut Isolate,
        literal: *const [i8; N],
        type_: NewStringType,
    ) -> Local<Self> {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, N_2 - 1)
    }
}

/// *
/// Converts an object to a null-terminated UTF-8-encoded character array.
/// Useful if you want to print the object.  If conversion to a string fails
/// (e.g. due to an exception in the toString() method of the object) then the
/// length() method returns 0 and the * operator returns NULL.
///
/// WARNING: This will unconditionally copy the contents of the JavaScript
/// string, and should be avoided in situations where performance is a concern.
/// Consider using WriteUtf8() instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__Utf8Value {
    pub str_: *mut i8,
    pub length_: usize,
}

impl rt::Destroy for String__Utf8Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut String__Utf8Value) { String__Utf8Value::dtor(this) }
}

impl String__Utf8Value {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut i8 { (*this).str_ }

    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const i8 { (*this).str_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }

    #[inline]
    pub unsafe fn as_view(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8>::new_T((*this).str_, (*this).length_)
    }
}

/// *
/// Converts an object to a two-byte (UTF-16-encoded) string.
///
/// If conversion to a string fails (eg. due to an exception in the toString()
/// method of the object) then the length() method returns 0 and the * operator
/// returns NULL.
///
/// WARNING: This will unconditionally copy the contents of the JavaScript
/// string, and should be avoided in situations where performance is a concern.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__Value {
    pub str_: *mut u16,
    pub length_: u32,
}

impl rt::Destroy for String__Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut String__Value) { String__Value::dtor(this) }
}

impl String__Value {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut u16 { (*this).str_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length_ }
}

/// *
/// Returns a view onto a string's contents.
///
/// WARNING: This does not copy the string's contents, and will therefore be
/// invalidated if the GC can move the string while the ValueView is alive. It
/// is therefore required that no GC or allocation can happen while there is an
/// active ValueView. This requirement may be relaxed in the future.
///
/// V8 strings are either encoded as one-byte or two-bytes per character.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__ValueView {
    pub flat_str_: Local<String_>,
    pub data8_: *const u8,
    pub length_: u32,
    pub is_one_byte_: bool,
    pub pad_21: [u8; 3],
    /// Avoid exposing the internal DisallowGarbageCollection scope.
    pub no_gc_debug_scope_: [i8; Internals::kDisallowGarbageCollectionSize as usize],
}

impl String__ValueView {
    #[inline(always)]
    pub unsafe fn data16_(&self) -> *mut *const u16 { (&raw const *self as *mut u8).add(8) as *mut *const u16 }
}

impl rt::Destroy for String__ValueView {
    #[inline(always)]
    unsafe fn destroy(this: *mut String__ValueView) { String__ValueView::dtor(this) }
}

impl String__ValueView {
    #[inline]
    pub unsafe fn data16(this: *const Self) -> *const u16 { *(*this).data16_() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length_ }

    #[inline]
    pub unsafe fn is_one_byte(this: *const Self) -> bool { (*this).is_one_byte_ }
}

impl String_ {
    /// Zero-length string specialization (templated string size includes
    /// terminator).
    #[inline]
    pub unsafe fn NewFromUtf8Literal_1(
        isolate: *mut Isolate,
        literal: *const [i8; 1],
        type_: NewStringType,
    ) -> Local<Self> {
        Self::Empty(isolate)
    }
}

/// *
/// A JavaScript symbol (ECMA-262 edition 6)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbol {
    pub _empty: u8,
}

impl Symbol {
    #[inline(always)]
    pub unsafe fn Cast(data: *mut Data) -> *mut Self { data as *mut Self }
}

/// *
/// A JavaScript numeric value (either Number or BigInt).
/// https://tc39.es/ecma262/#sec-numeric-types
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Numeric {
    pub _empty: u8,
}

/// *
/// A JavaScript number value (ECMA-262, 4.3.20)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Number {
    pub _empty: u8,
}

impl Number {
    #[inline(always)]
    pub unsafe fn New_i8(isolate: *mut Isolate, value: i8) -> Local<Self> { Self::NewFromInt32(isolate, value as i32) }

    #[inline(always)]
    pub unsafe fn New_i32(isolate: *mut Isolate, value: i32) -> Local<Self> { Self::NewFromInt32(isolate, value) }

    #[inline(always)]
    pub unsafe fn New_u32(isolate: *mut Isolate, value: u32) -> Local<Self> { Self::NewFromUint32(isolate, value) }

    #[inline(always)]
    pub unsafe fn Cast(data: *mut Data) -> *mut Self { data as *mut Self }
}

/// *
/// A JavaScript value representing a signed integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Integer {
    pub _empty: u8,
}

/// *
/// A JavaScript value representing a 32-bit signed integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32 {
    pub _empty: u8,
}

impl Int32 {
    #[inline(always)]
    pub unsafe fn Cast(data: *mut Data) -> *mut Self { data as *mut Self }
}

/// *
/// A JavaScript value representing a 32-bit unsigned integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32 {
    pub _empty: u8,
}

/// *
/// A JavaScript BigInt value (https://tc39.es/proposal-bigint)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt {
    pub _empty: u8,
}

impl String_ {
    /// *
    /// A zero length string.
    #[inline(always)]
    pub unsafe fn Empty(isolate: *mut Isolate) -> Local<Self> {
        let slot = Internals::GetRootSlot(isolate, Internals::kEmptyStringRootIndex);
        Local::<Self>::FromSlot(slot)
    }

    /// Reads the resource of the external string at {obj}. Generally returns a
    /// resource unless corruption results in sandbox violations.
    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn ReadExternalStringResource(
        isolate: *mut Isolate,
        obj: usize,
    ) -> *mut String__ExternalStringResourceBase {
        // The resource field references a cppgc wrapper object (through the
        // CppHeapPointerTable when pointer compression is enabled), which in turn
        // holds the resource. The wrapper is nullptr if the type check fails.
        let wrapper = ReadCppHeapPointerField::<rt::c_void>(
            isolate,
            obj,
            Internals::kStringResourceOffset,
            TagRange::new(cpp_heap_pointer_tag::kExternalStringResourceTag),
        ) as usize;
        if wrapper == kNullAddress {
            return std::ptr::null_mut::<String__ExternalStringResourceBase>();
        }
        *(wrapper.wrapping_add(Internals::kExternalStringResourceWrapperResourceOffset as usize)
            as *const *mut String__ExternalStringResourceBase)
    }

    /// *
    /// Get the ExternalStringResource for an external string.  Returns
    /// NULL if IsExternal() doesn't return true.
    /// /
    /// TODO(pthier): Change return type to const ExternalStringResource*.
    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn GetExternalStringResource(this: *const Self) -> *mut String__ExternalStringResource {
        let obj = ValueHelper::ValueAsAddress::<Self>(this);
        let result: *mut String__ExternalStringResource =
            if Internals::IsExternalTwoByteString(Internals::GetInstanceType(obj)) {
                let isolate = Internals::GetCurrentIsolate();
                Self::ReadExternalStringResource(isolate, obj) as *mut String__ExternalStringResource
            } else {
                Self::GetExternalStringResourceSlow(this)
            };
        result
    }

    /// *
    /// Get the ExternalOneByteStringResource for an external one-byte string.
    /// Returns NULL if IsExternalOneByte() doesn't return true.
    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn GetExternalOneByteStringResource(this: *const Self) -> *const String__ExternalOneByteStringResource {
        let obj = ValueHelper::ValueAsAddress::<Self>(this);
        let result: *const String__ExternalOneByteStringResource =
            if Internals::IsExternalOneByteString(Internals::GetInstanceType(obj)) {
                let isolate = Internals::GetCurrentIsolate();
                Self::ReadExternalStringResource(isolate, obj) as *const String__ExternalOneByteStringResource
            } else {
                Self::GetExternalOneByteStringResourceSlow(this)
            };
        result
    }

    /// *
    /// If the string is an external string, return the ExternalStringResourceBase
    /// regardless of the encoding, otherwise return NULL.  The encoding of the
    /// string is returned in encoding_out.
    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn GetExternalStringResourceBase_Isolate_ptr(
        this: *const Self,
        isolate: *mut Isolate,
        encoding_out: *mut String__Encoding,
    ) -> *mut String__ExternalStringResourceBase {
        let obj = ValueHelper::ValueAsAddress::<Self>(this);
        let type_ = Internals::GetInstanceType(obj) & Internals::kStringRepresentationAndEncodingMask;
        *encoding_out = (type_ & Internals::kStringEncodingMask) as String__Encoding;
        let resource: *mut String__ExternalStringResourceBase = if type_ == Internals::kExternalOneByteRepresentationTag
            || type_ == Internals::kExternalTwoByteRepresentationTag
        {
            Self::ReadExternalStringResource(isolate, obj)
        } else {
            Self::GetExternalStringResourceBaseSlow(this, encoding_out)
        };
        resource
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn GetExternalStringResourceBase(
        this: *const Self,
        encoding_out: *mut String__Encoding,
    ) -> *mut String__ExternalStringResourceBase {
        let isolate = Internals::GetCurrentIsolate();
        Self::GetExternalStringResourceBase_Isolate_ptr(this, isolate, encoding_out)
    }
}

// --- Statics ---

#[inline(always)]
pub unsafe fn Undefined(isolate: *mut Isolate) -> Local<Primitive> {
    let slot = Internals::GetRootSlot(isolate, Internals::kUndefinedValueRootIndex);
    Local::<Primitive>::FromSlot(slot)
}

#[inline(always)]
pub unsafe fn Null(isolate: *mut Isolate) -> Local<Primitive> {
    let slot = Internals::GetRootSlot(isolate, Internals::kNullValueRootIndex);
    Local::<Primitive>::FromSlot(slot)
}

#[inline(always)]
pub unsafe fn True(isolate: *mut Isolate) -> Local<Boolean> {
    let slot = Internals::GetRootSlot(isolate, Internals::kTrueValueRootIndex);
    Local::<Boolean>::FromSlot(slot)
}

#[inline(always)]
pub unsafe fn False(isolate: *mut Isolate) -> Local<Boolean> {
    let slot = Internals::GetRootSlot(isolate, Internals::kFalseValueRootIndex);
    Local::<Boolean>::FromSlot(slot)
}

impl Boolean {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: bool) -> Local<Self> {
        if value { True(isolate) } else { False(isolate) }
    }
}
