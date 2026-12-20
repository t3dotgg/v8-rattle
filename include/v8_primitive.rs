// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-primitive.h

use crate::include::v8_data::Data;
use crate::include::v8_internal::{API_SYSTEM_POINTER_SIZE, Internals};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::{CppHeapPointerTagRange, NULL_ADDRESS, ValueHelper};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_sandbox::{cpp_heap_pointer_tag, read_cpp_heap_pointer_field};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string;

/// The superclass of primitive values.  See ECMA-262 4.3.2.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Primitive {
    pub _empty: u8,
}

/// A primitive boolean value (ECMA-262, 4.3.14).  Either the true
/// or false value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Boolean {
    pub _empty: u8,
}

/// An array to hold Primitive values. This is used by the embedder to
/// pass host defined options to the ScriptOptions during compilation.
///
/// This is passed back to the embedder as part of
/// host_import_module_dynamically_callback for module loading.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveArray {
    pub _empty: u8,
}

/// A superclass for symbols and strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Name {
    pub _empty: u8,
}

/// A flag describing different modes of string creation.
///
/// Aside from performance implications there are no differences between the two
/// creation modes.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NewStringType {
    /// Create a new string, always allocating new storage memory.
    Normal,
    /// Acts as a hint that the string should be created in the
    /// old generation heap space and be deduplicated if an identical string
    /// already exists.
    Internalized,
}

/// A JavaScript string value (ECMA-262, 4.3.17).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct String {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StringEncoding {
    UNKNOWN_ENCODING = 1,
    TWO_BYTE_ENCODING = 0,
    ONE_BYTE_ENCODING = 8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteFlags {
    pub _empty: u8,
}

pub type WriteFlagsEnum = u32;
impl WriteFlags {
    pub const NONE: WriteFlagsEnum = 0;
    /// Indicates that the output string should be null-terminated. In that
    /// case, the output buffer must include sufficient space for the
    /// additional null character.
    pub const NULL_TERMINATE: WriteFlagsEnum = 1;
    /// Used by write_utf8 to replace orphan surrogate code units with the
    /// unicode replacement character. Needs to be set to guarantee valid UTF-8
    /// output.
    pub const REPLACE_INVALID_UTF8: WriteFlagsEnum = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringResourceBase {
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryUsageRecorder {
    pub vptr: *const rt::Table,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryUsageRecorderVtable {
    pub record_shared_memory_usage: unsafe fn(*mut SharedMemoryUsageRecorder, *const rt::c_void, usize),
}

impl ExternalStringResourceBase {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ExternalStringResourceBaseVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_is_cacheable(this: *const Self) -> bool {
        ((**(this as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(this)
    }

    /// If a string is cacheable, the value returned by
    /// ExternalStringResource::data() may be cached, otherwise it is not
    /// expected to be stable beyond the current top-level task.
    #[inline]
    pub unsafe fn is_cacheable(this: *const Self) -> bool { true }

    /// Internally V8 will call this Unaccount method when the external string
    /// resource should be unaccounted for. This method can be overridden in
    /// subclasses to control how allocated external bytes are accounted.
    ///
    /// Implementations must not allocate on the V8 heap, trigger garbage
    /// collection, or execute JavaScript.
    #[inline]
    pub unsafe fn unaccount(this: *mut Self, isolate: *mut Isolate) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_estimate_memory_usage(this: *const Self) -> usize {
        ((**(this as *const *const ExternalStringResourceBaseVtable)).estimate_memory_usage)(this)
    }

    /// Returns an estimate of the memory occupied by this external string, to be
    /// used by V8 when producing a heap snapshot. If this function returns
    /// DEFAULT_MEMORY_ESTIMATE, then V8 will estimate the external size based on
    /// the string length. This function should return only memory that is
    /// uniquely owned by this resource. If the resource has shared ownership of
    /// a secondary allocation, it can report that memory by implementing
    /// estimate_shared_memory_usage.
    #[inline]
    pub unsafe fn estimate_memory_usage(this: *const Self) -> usize { Self::DEFAULT_MEMORY_ESTIMATE }

    pub const DEFAULT_MEMORY_ESTIMATE: usize = usize::MAX;
}

impl SharedMemoryUsageRecorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(SHARED_MEMORY_USAGE_RECORDER_VTABLE) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static SHARED_MEMORY_USAGE_RECORDER_VTABLE: rt::Const<(rt::VTable<SharedMemoryUsageRecorderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedMemoryUsageRecorderVtable { record_shared_memory_usage: |p0, p1, p2| rt::pure_virtual() },
    },));

impl ExternalStringResourceBase {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_estimate_shared_memory_usage(this: *const Self, recorder: *mut SharedMemoryUsageRecorder) {
        ((**(this as *const *const ExternalStringResourceBaseVtable)).estimate_shared_memory_usage)(this, recorder)
    }

    /// Estimates memory that this string resource may share with other string
    /// resources, to be used by V8 when producing a heap snapshot.
    #[inline]
    pub unsafe fn estimate_shared_memory_usage(this: *const Self, recorder: *mut SharedMemoryUsageRecorder) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(EXTERNAL_STRING_RESOURCE_BASE_VTABLE) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_dispose(this: *mut Self) {
        ((**(this as *const *const ExternalStringResourceBaseVtable)).dispose)(this)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Internally V8 will call this Dispose method when the external string
    /// resource is no longer needed. The default implementation will use the
    /// delete operator. This method can be overridden in subclasses to
    /// control how allocated external string resources are disposed.
    ///
    /// Implementations must not allocate on the V8 heap, trigger garbage
    /// collection, or execute JavaScript.
    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        if !this.is_null() {
            Self::delete(this);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_lock(this: *const Self) {
        ((**(this as *const *const ExternalStringResourceBaseVtable)).lock)(this)
    }

    /// For a non-cacheable string, the value returned by
    /// |ExternalStringResource::data()| has to be stable between |Lock()| and
    /// |Unlock()|, that is the string must behave as is |is_cacheable()| returned
    /// true.
    ///
    /// These two functions must be thread-safe, and can be called from anywhere.
    /// They also must handle lock depth, in the sense that each can be called
    /// several times, from different threads, and unlocking should only happen
    /// when the balance of Lock() and Unlock() calls is 0.
    #[inline]
    pub unsafe fn lock(this: *const Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_unlock(this: *const Self) {
        ((**(this as *const *const ExternalStringResourceBaseVtable)).unlock)(this)
    }

    /// Unlocks the string.
    #[inline]
    pub unsafe fn unlock(this: *const Self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringResourceBaseVtable {
    pub destroy: unsafe fn(*mut ExternalStringResourceBase),
    pub delete: unsafe fn(*mut ExternalStringResourceBase),
    pub is_cacheable: unsafe fn(*const ExternalStringResourceBase) -> bool,
    pub unaccount: unsafe fn(*mut ExternalStringResourceBase, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const ExternalStringResourceBase) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const ExternalStringResourceBase, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut ExternalStringResourceBase),
    pub lock: unsafe fn(*const ExternalStringResourceBase),
    pub unlock: unsafe fn(*const ExternalStringResourceBase),
}

/// An ExternalStringResource is a wrapper around a two-byte string
/// buffer that resides outside V8's heap. Implement an
/// ExternalStringResource to manage the life cycle of the underlying
/// buffer.  Note that the string data must be immutable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringResource {
    pub base: ExternalStringResourceBase,
    pub cached_data: *const u16,
}

impl ExternalStringResource {
    /// Override the destructor to manage the life cycle of the underlying
    /// buffer.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExternalStringResourceBase::destroy(this as *mut ExternalStringResourceBase);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// The string data from the underlying buffer. If the resource is cacheable
    /// then data() must return the same value for all invocations.
    #[inline(always)]
    pub unsafe fn data(this: *const Self) -> *const u16 {
        ((**(this as *const *const ExternalStringResourceVtable)).data)(this)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// The length of the string. That is, the number of two-byte characters.
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> usize {
        ((**(this as *const *const ExternalStringResourceVtable)).length)(this)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns the cached data from the underlying buffer. This method can be
    /// called only for cacheable resources (i.e. is_cacheable() == true) and only
    /// after UpdateDataCache() was called.
    #[inline]
    pub unsafe fn cached_data(this: *const Self) -> *const u16 {
        Self::check_cached_data_invariants(this);
        (*this).cached_data
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalStringResourceBase::new(), cached_data: std::ptr::null::<u16>() };
        this.base.vptr = rt::table!(EXTERNAL_STRING_RESOURCE_VTABLE);
        this
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringResourceVtable {
    pub destroy: unsafe fn(*mut ExternalStringResource),
    pub delete: unsafe fn(*mut ExternalStringResource),
    pub is_cacheable: unsafe fn(*const ExternalStringResource) -> bool,
    pub unaccount: unsafe fn(*mut ExternalStringResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const ExternalStringResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const ExternalStringResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut ExternalStringResource),
    pub lock: unsafe fn(*const ExternalStringResource),
    pub unlock: unsafe fn(*const ExternalStringResource),
    pub data: unsafe fn(*const ExternalStringResource) -> *const u16,
    pub length: unsafe fn(*const ExternalStringResource) -> usize,
}

// An ExternalOneByteStringResource is a wrapper around an one-byte
// string buffer that resides outside V8's heap. Implement an
// ExternalOneByteStringResource to manage the life cycle of the
// underlying buffer.  Note that the string data must be immutable
// and that the data must be Latin-1 and not UTF-8, which would require
// special treatment internally in the engine and do not allow efficient
// indexing.  Use String::New or convert to 16 bit data for non-Latin1.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalOneByteStringResource {
    pub base: ExternalStringResourceBase,
    pub cached_data: *const i8,
}

impl ExternalOneByteStringResource {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ExternalOneByteStringResourceVtable)).delete)(this)
    }

    /// Override the destructor to manage the life cycle of the underlying
    /// buffer.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExternalStringResourceBase::destroy(this as *mut ExternalStringResourceBase);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// The string data from the underlying buffer. If the resource is cacheable
    /// then data() must return the same value for all invocations.
    #[inline(always)]
    pub unsafe fn data(this: *const Self) -> *const i8 {
        ((**(this as *const *const ExternalOneByteStringResourceVtable)).data)(this)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// The number of Latin-1 characters in the string.
    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> usize {
        ((**(this as *const *const ExternalOneByteStringResourceVtable)).length)(this)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns the cached data from the underlying buffer. If the resource is
    /// uncacheable or if UpdateDataCache() was not called before, it has
    /// undefined behaviour.
    #[inline]
    pub unsafe fn cached_data(this: *const Self) -> *const i8 {
        Self::check_cached_data_invariants(this);
        (*this).cached_data
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalStringResourceBase::new(), cached_data: std::ptr::null::<i8>() };
        this.base.vptr = rt::table!(EXTERNAL_ONE_BYTE_STRING_RESOURCE_VTABLE);
        this
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalOneByteStringResourceVtable {
    pub destroy: unsafe fn(*mut ExternalOneByteStringResource),
    pub delete: unsafe fn(*mut ExternalOneByteStringResource),
    pub is_cacheable: unsafe fn(*const ExternalOneByteStringResource) -> bool,
    pub unaccount: unsafe fn(*mut ExternalOneByteStringResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const ExternalOneByteStringResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const ExternalOneByteStringResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut ExternalOneByteStringResource),
    pub lock: unsafe fn(*const ExternalOneByteStringResource),
    pub unlock: unsafe fn(*const ExternalOneByteStringResource),
    pub data: unsafe fn(*const ExternalOneByteStringResource) -> *const i8,
    pub length: unsafe fn(*const ExternalOneByteStringResource) -> usize,
}

/// Converts an object to a null-terminated UTF-8-encoded character array.
/// Useful if you want to print the object.  If conversion to a string fails
/// (e.g. due to an exception in the toString() method of the object) then the
/// length() method returns 0 and the * operator returns NULL.
///
/// WARNING: This will unconditionally copy the contents of the JavaScript
/// string, and should be avoided in situations where performance is a concern.
/// Consider using write_utf8() instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8Value {
    pub str_: *mut i8,
    pub length: usize,
}

impl Utf8Value {
    #[inline]
    pub unsafe fn deref_mut(this: *mut Self) -> *mut i8 { (*this).str_ }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const i8 { (*this).str_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }

    #[inline]
    pub unsafe fn as_view(this: *const Self) -> string_view { string_view::with_s((*this).str_, (*this).length) }
}

impl rt::Destroy for Utf8Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut Utf8Value) { Utf8Value::destroy(this) }
}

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
pub struct StringValue {
    pub str_: *mut u16,
    pub length: u32,
}

impl StringValue {
    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut u16 { (*this).str_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length }
}

impl rt::Destroy for StringValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringValue) { StringValue::destroy(this) }
}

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
pub struct ValueView {
    pub flat_str: Local<String>,
    pub data8: *const u8,
    pub length: u32,
    pub is_one_byte: bool,
    pub pad_21: [u8; 3],
    /// Avoid exposing the internal DisallowGarbageCollection scope.
    pub no_gc_debug_scope: [i8; Internals::DISALLOW_GARBAGE_COLLECTION_SIZE as usize],
}

impl ValueView {
    #[inline(always)]
    pub unsafe fn data16_value(&self) -> *mut *const u16 { &raw const self.data8 as *mut *const u16 }
}

impl ValueView {
    #[inline]
    pub unsafe fn data16(this: *const Self) -> *const u16 { *(*this).data16_value() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length }

    #[inline]
    pub unsafe fn is_one_byte(this: *const Self) -> bool { (*this).is_one_byte }
}

impl rt::Destroy for ValueView {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueView) { ValueView::destroy(this) }
}

impl String {
    pub const MAX_LENGTH: i32 = if API_SYSTEM_POINTER_SIZE == 4 { (1 << 28) - 16 } else { (1 << 29) - 24 };
}

impl StringEncoding {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if !matches!(number, 0..=1 | 8) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(not(feature = "libv8.so"))]
pub static EXTERNAL_STRING_RESOURCE_BASE_VTABLE: rt::Const<(rt::VTable<ExternalStringResourceBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalStringResourceBaseVtable {
            destroy: ExternalStringResourceBase::destroy,
            delete: |p0| unsafe {
                ExternalStringResourceBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: ExternalStringResourceBase::is_cacheable,
            unaccount: ExternalStringResourceBase::unaccount,
            estimate_memory_usage: ExternalStringResourceBase::estimate_memory_usage,
            estimate_shared_memory_usage: ExternalStringResourceBase::estimate_shared_memory_usage,
            dispose: ExternalStringResourceBase::dispose,
            lock: ExternalStringResourceBase::lock,
            unlock: ExternalStringResourceBase::unlock,
        },
    },));

#[cfg(not(feature = "libv8.so"))]
pub static EXTERNAL_STRING_RESOURCE_VTABLE: rt::Const<(rt::VTable<ExternalStringResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalStringResourceVtable {
            destroy: ExternalStringResource::destroy,
            delete: |p0| unsafe {
                ExternalStringResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: |p0| rt::pure_virtual(),
            length: |p0| rt::pure_virtual(),
        },
    },));

#[cfg(not(feature = "libv8.so"))]
pub static EXTERNAL_ONE_BYTE_STRING_RESOURCE_VTABLE: rt::Const<(rt::VTable<ExternalOneByteStringResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalOneByteStringResourceVtable {
            destroy: ExternalOneByteStringResource::destroy,
            delete: |p0| unsafe {
                ExternalOneByteStringResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: |p0| rt::pure_virtual(),
            length: |p0| rt::pure_virtual(),
        },
    },));

impl String {
    #[inline(always)]
    pub unsafe fn cast(data: *mut Data) -> *mut Self { data as *mut Self }

    /// Allocates a new string from a UTF-8 literal. This is equivalent to calling
    /// String::NewFromUtf(isolate, "...").to_local_checked(), but without the check
    /// overhead.
    ///
    /// When called on a string literal containing '\0', the inferred length is the
    /// length of the input array minus 1 (for the final '\0') and not the value
    /// returned by strlen.
    #[inline]
    pub unsafe fn new_from_utf8_literal_with_type<const N: usize, const N_2: i32>(
        isolate: *mut Isolate,
        literal: *const [i8; N],
        type_: NewStringType,
    ) -> Local<Self> {
        Self::new_from_utf8_literal_str(isolate, literal as *const i8, type_, N_2 - 1)
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ExternalStringResource as string::Data<u16>: data(this: *const Self) -> *const u16 = Self::data);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ExternalOneByteStringResource as string::Data<i8>: data(this: *const Self) -> *const i8 = Self::data);

impl String {
    /// Zero-length string specialization (templated string size includes
    /// terminator).
    #[inline]
    pub unsafe fn new_from_utf8_literal(isolate: *mut Isolate, literal: *const [i8; 1]) -> Local<Self> {
        Self::empty(isolate)
    }
}

/// A JavaScript symbol (ECMA-262 edition 6)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbol {
    pub _empty: u8,
}

impl Symbol {
    #[inline(always)]
    pub unsafe fn cast(data: *mut Data) -> *mut Self { data as *mut Self }
}

/// A JavaScript numeric value (either Number or BigInt).
/// https://tc39.es/ecma262/#sec-numeric-types
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Numeric {
    pub _empty: u8,
}

/// A JavaScript number value (ECMA-262, 4.3.20)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Number {
    pub _empty: u8,
}

impl Number {
    #[inline(always)]
    pub unsafe fn make(isolate: *mut Isolate, value: i8) -> Local<Self> { Self::new_from_int32(isolate, value as i32) }

    #[inline(always)]
    pub unsafe fn make_i32(isolate: *mut Isolate, value: i32) -> Local<Self> { Self::new_from_int32(isolate, value) }

    #[inline(always)]
    pub unsafe fn make_u32(isolate: *mut Isolate, value: u32) -> Local<Self> { Self::new_from_uint32(isolate, value) }

    #[inline(always)]
    pub unsafe fn cast(data: *mut Data) -> *mut Self { data as *mut Self }
}

/// A JavaScript value representing a signed integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Integer {
    pub _empty: u8,
}

/// A JavaScript value representing a 32-bit signed integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32 {
    pub _empty: u8,
}

impl Int32 {
    #[inline(always)]
    pub unsafe fn cast(data: *mut Data) -> *mut Self { data as *mut Self }
}

/// A JavaScript value representing a 32-bit unsigned integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32 {
    pub _empty: u8,
}

/// A JavaScript BigInt value (https://tc39.es/proposal-bigint)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt {
    pub _empty: u8,
}

impl String {
    /// A zero length string.
    #[inline(always)]
    pub unsafe fn empty(isolate: *mut Isolate) -> Local<Self> {
        let slot = Internals::get_root_slot(isolate, Internals::EMPTY_STRING_ROOT_INDEX);
        Local::from_slot(slot)
    }

    /// Reads the resource of the external string at {obj}. Generally returns a
    /// resource unless corruption results in sandbox violations.
    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn read_external_string_resource(isolate: *mut Isolate, obj: usize) -> *mut ExternalStringResourceBase {
        // The resource field references a cppgc wrapper object (through the
        // CppHeapPointerTable when pointer compression is enabled), which in turn
        // holds the resource. The wrapper is nullptr if the type check fails.
        let wrapper = read_cpp_heap_pointer_field::<rt::c_void>(
            isolate,
            obj,
            Internals::STRING_RESOURCE_OFFSET,
            CppHeapPointerTagRange::new(cpp_heap_pointer_tag::EXTERNAL_STRING_RESOURCE_TAG),
        ) as usize;
        if wrapper == NULL_ADDRESS {
            return std::ptr::null_mut::<ExternalStringResourceBase>();
        }
        *((wrapper + Internals::EXTERNAL_STRING_RESOURCE_WRAPPER_RESOURCE_OFFSET as usize)
            as *const *mut ExternalStringResourceBase)
    }

    /// Get the ExternalStringResource for an external string.  Returns
    /// NULL if is_external() doesn't return true.
    /// /
    /// TODO(pthier): Change return type to const ExternalStringResource*.
    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn get_external_string_resource(this: *const Self) -> *mut ExternalStringResource {
        let obj = ValueHelper::value_as_address::<Self>(this);
        let result: *mut ExternalStringResource =
            if Internals::is_external_two_byte_string(Internals::get_instance_type(obj)) {
                let isolate = Internals::get_current_isolate();
                Self::read_external_string_resource(isolate, obj) as *mut ExternalStringResource
            } else {
                Self::get_external_string_resource_slow(this)
            };
        result
    }

    /// Get the ExternalOneByteStringResource for an external one-byte string.
    /// Returns NULL if is_external_one_byte() doesn't return true.
    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn get_external_one_byte_string_resource(this: *const Self) -> *const ExternalOneByteStringResource {
        let obj = ValueHelper::value_as_address::<Self>(this);
        let result: *const ExternalOneByteStringResource =
            if Internals::is_external_one_byte_string(Internals::get_instance_type(obj)) {
                let isolate = Internals::get_current_isolate();
                Self::read_external_string_resource(isolate, obj) as *const ExternalOneByteStringResource
            } else {
                Self::get_external_one_byte_string_resource_slow(this)
            };
        result
    }

    /// If the string is an external string, return the ExternalStringResourceBase
    /// regardless of the encoding, otherwise return NULL.  The encoding of the
    /// string is returned in encoding_out.
    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn get_external_string_resource_base_isolate(
        this: *const Self,
        isolate: *mut Isolate,
        encoding_out: *mut StringEncoding,
    ) -> *mut ExternalStringResourceBase {
        let obj = ValueHelper::value_as_address::<Self>(this);
        let type_ = Internals::get_instance_type(obj) & Internals::STRING_REPRESENTATION_AND_ENCODING_MASK;
        *encoding_out = StringEncoding::from_raw((type_ & Internals::STRING_ENCODING_MASK) as u32);
        let resource: *mut ExternalStringResourceBase = if type_ == Internals::EXTERNAL_ONE_BYTE_REPRESENTATION_TAG
            || type_ == Internals::EXTERNAL_TWO_BYTE_REPRESENTATION_TAG
        {
            Self::read_external_string_resource(isolate, obj)
        } else {
            Self::get_external_string_resource_base_slow(this, encoding_out)
        };
        resource
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn get_external_string_resource_base(
        this: *const Self,
        encoding_out: *mut StringEncoding,
    ) -> *mut ExternalStringResourceBase {
        let isolate = Internals::get_current_isolate();
        Self::get_external_string_resource_base_isolate(this, isolate, encoding_out)
    }
}

// --- Statics ---

#[inline(always)]
pub unsafe fn undefined(isolate: *mut Isolate) -> Local<Primitive> {
    let slot = Internals::get_root_slot(isolate, Internals::UNDEFINED_VALUE_ROOT_INDEX);
    Local::from_slot(slot)
}

#[inline(always)]
pub unsafe fn null(isolate: *mut Isolate) -> Local<Primitive> {
    let slot = Internals::get_root_slot(isolate, Internals::NULL_VALUE_ROOT_INDEX);
    Local::from_slot(slot)
}

#[inline(always)]
pub unsafe fn true_(isolate: *mut Isolate) -> Local<Boolean> {
    let slot = Internals::get_root_slot(isolate, Internals::TRUE_VALUE_ROOT_INDEX);
    Local::from_slot(slot)
}

#[inline(always)]
pub unsafe fn false_(isolate: *mut Isolate) -> Local<Boolean> {
    let slot = Internals::get_root_slot(isolate, Internals::FALSE_VALUE_ROOT_INDEX);
    Local::from_slot(slot)
}

impl Boolean {
    #[inline(always)]
    pub unsafe fn make(isolate: *mut Isolate, value: bool) -> Local<Self> {
        if value { true_(isolate) } else { false_(isolate) }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_primitive.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
