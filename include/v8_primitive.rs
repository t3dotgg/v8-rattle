// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-primitive.h

use crate::include::v8_data::Data;
use crate::include::v8_internal::{Internals, ValueHelper, kApiSystemPointerSize, kNullAddress};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Boolean, Local_Number, Local_Primitive, Local_String_};
use crate::include::v8_sandbox::cpp_heap_pointer_tag;
use crate::lib::string_view::string_view;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::include::v8_sandbox::ReadCppHeapPointerField_void;

// *
// The superclass of primitive values.  See ECMA-262 4.3.2.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Primitive {
    pub _empty: u8,
}

// *
// A primitive boolean value (ECMA-262, 4.3.14).  Either the true
// or false value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Boolean {
    pub _empty: u8,
}

// *
// An array to hold Primitive values. This is used by the embedder to
// pass host defined options to the ScriptOptions during compilation.
//
// This is passed back to the embedder as part of
// HostImportModuleDynamicallyCallback for module loading.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveArray {
    pub _empty: u8,
}

// *
// A superclass for symbols and strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Name {
    pub _empty: u8,
}

// *
// A flag describing different modes of string creation.
//
// Aside from performance implications there are no differences between the two
// creation modes.
pub type NewStringType = i32;
pub mod new_string_type {
    pub const kNormal: i32 = 0;
    pub const kInternalized: i32 = 1;
}

// *
// A JavaScript string value (ECMA-262, 4.3.17).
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
    pub const kNullTerminate: String__WriteFlags_Enum = 1;
    pub const kReplaceInvalidUtf8: String__WriteFlags_Enum = 2;
}

pub static ExternalStringResourceBase_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v86String26ExternalStringResourceBaseE"));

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
    type_info: ExternalStringResourceBase_TYPE_INFO.p(),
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

    // *
    // If a string is cacheable, the value returned by
    // ExternalStringResource::data() may be cached, otherwise it is not
    // expected to be stable beyond the current top-level task.
    #[inline]
    pub unsafe fn IsCacheable(this: *const Self) -> bool { true }

    // *
    // Internally V8 will call this Unaccount method when the external string
    // resource should be unaccounted for. This method can be overridden in
    // subclasses to control how allocated external bytes are accounted.
    //
    // Implementations must not allocate on the V8 heap, trigger garbage
    // collection, or execute JavaScript.
    #[inline]
    pub unsafe fn Unaccount(this: *mut Self, isolate: *mut Isolate) {}

    // *
    // Returns an estimate of the memory occupied by this external string, to be
    // used by V8 when producing a heap snapshot. If this function returns
    // kDefaultMemoryEstimate, then V8 will estimate the external size based on
    // the string length. This function should return only memory that is
    // uniquely owned by this resource. If the resource has shared ownership of
    // a secondary allocation, it can report that memory by implementing
    // EstimateSharedMemoryUsage.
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
    // *
    // Estimates memory that this string resource may share with other string
    // resources, to be used by V8 when producing a heap snapshot.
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

    // *
    // Internally V8 will call this Dispose method when the external string
    // resource is no longer needed. The default implementation will use the
    // delete operator. This method can be overridden in subclasses to
    // control how allocated external string resources are disposed.
    //
    // Implementations must not allocate on the V8 heap, trigger garbage
    // collection, or execute JavaScript.
    #[inline]
    pub unsafe fn Dispose(this: *mut Self) {
        if !this.is_null() {
            ((**(this as *const *const String__ExternalStringResourceBase_vtable)).delete)(this);
        }
    }

    // *
    // For a non-cacheable string, the value returned by
    // |ExternalStringResource::data()| has to be stable between |Lock()| and
    // |Unlock()|, that is the string must behave as is |IsCacheable()| returned
    // true.
    //
    // These two functions must be thread-safe, and can be called from anywhere.
    // They also must handle lock depth, in the sense that each can be called
    // several times, from different threads, and unlocking should only happen
    // when the balance of Lock() and Unlock() calls is 0.
    #[inline]
    pub unsafe fn Lock(this: *const Self) {}

    // *
    // Unlocks the string.
    #[inline]
    pub unsafe fn Unlock(this: *const Self) {}
}

pub static ExternalStringResource_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v86String22ExternalStringResourceE", ExternalStringResourceBase_TYPE_INFO.p()),
);

// *
// An ExternalStringResource is a wrapper around a two-byte string
// buffer that resides outside V8's heap. Implement an
// ExternalStringResource to manage the life cycle of the underlying
// buffer.  Note that the string data must be immutable.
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
        type_info: ExternalStringResource_TYPE_INFO.p() as *const rt::TypeInfo,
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
    // *
    // Override the destructor to manage the life cycle of the underlying
    // buffer.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalStringResourceBase::dtor(this as *mut String__ExternalStringResourceBase);
    }

    // *
    // Returns the cached data from the underlying buffer. This method can be
    // called only for cacheable resources (i.e. IsCacheable() == true) and only
    // after UpdateDataCache() was called.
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

pub static ExternalOneByteStringResource_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v86String29ExternalOneByteStringResourceE", ExternalStringResourceBase_TYPE_INFO.p()),
);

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
    type_info: ExternalOneByteStringResource_TYPE_INFO.p() as *const rt::TypeInfo,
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
    // *
    // Override the destructor to manage the life cycle of the underlying
    // buffer.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalStringResourceBase::dtor(this as *mut String__ExternalStringResourceBase);
    }

    // *
    // Returns the cached data from the underlying buffer. If the resource is
    // uncacheable or if UpdateDataCache() was not called before, it has
    // undefined behaviour.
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

    // *
    // Allocates a new string from a UTF-8 literal. This is equivalent to calling
    // String::NewFromUtf(isolate, "...").ToLocalChecked(), but without the check
    // overhead.
    //
    // When called on a string literal containing '\0', the inferred length is the
    // length of the input array minus 1 (for the final '\0') and not the value
    // returned by strlen.
    #[inline]
    pub unsafe fn NewFromUtf8Literal_10(
        isolate: *mut Isolate,
        literal: *const [i8; 10],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 10 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_12(
        isolate: *mut Isolate,
        literal: *const [i8; 12],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 12 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_13(
        isolate: *mut Isolate,
        literal: *const [i8; 13],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 13 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_14(
        isolate: *mut Isolate,
        literal: *const [i8; 14],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 14 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_15(
        isolate: *mut Isolate,
        literal: *const [i8; 15],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 15 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_17(
        isolate: *mut Isolate,
        literal: *const [i8; 17],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 17 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_18(
        isolate: *mut Isolate,
        literal: *const [i8; 18],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 18 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_19(
        isolate: *mut Isolate,
        literal: *const [i8; 19],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 19 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_20(
        isolate: *mut Isolate,
        literal: *const [i8; 20],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 20 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_21(
        isolate: *mut Isolate,
        literal: *const [i8; 21],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 21 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_22(
        isolate: *mut Isolate,
        literal: *const [i8; 22],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 22 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_23(
        isolate: *mut Isolate,
        literal: *const [i8; 23],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 23 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_24(
        isolate: *mut Isolate,
        literal: *const [i8; 24],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 24 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_25(
        isolate: *mut Isolate,
        literal: *const [i8; 25],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 25 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_27(
        isolate: *mut Isolate,
        literal: *const [i8; 27],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 27 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_28(
        isolate: *mut Isolate,
        literal: *const [i8; 28],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 28 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_29(
        isolate: *mut Isolate,
        literal: *const [i8; 29],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 29 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_2(
        isolate: *mut Isolate,
        literal: *const [i8; 2],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 2 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_32(
        isolate: *mut Isolate,
        literal: *const [i8; 32],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 32 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_35(
        isolate: *mut Isolate,
        literal: *const [i8; 35],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 35 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_36(
        isolate: *mut Isolate,
        literal: *const [i8; 36],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 36 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_37(
        isolate: *mut Isolate,
        literal: *const [i8; 37],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 37 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_38(
        isolate: *mut Isolate,
        literal: *const [i8; 38],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 38 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_3(
        isolate: *mut Isolate,
        literal: *const [i8; 3],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 3 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_41(
        isolate: *mut Isolate,
        literal: *const [i8; 41],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 41 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_42(
        isolate: *mut Isolate,
        literal: *const [i8; 42],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 42 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_43(
        isolate: *mut Isolate,
        literal: *const [i8; 43],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 43 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_49(
        isolate: *mut Isolate,
        literal: *const [i8; 49],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 49 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_4(
        isolate: *mut Isolate,
        literal: *const [i8; 4],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 4 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_51(
        isolate: *mut Isolate,
        literal: *const [i8; 51],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 51 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_53(
        isolate: *mut Isolate,
        literal: *const [i8; 53],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 53 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_57(
        isolate: *mut Isolate,
        literal: *const [i8; 57],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 57 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_59(
        isolate: *mut Isolate,
        literal: *const [i8; 59],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 59 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_5(
        isolate: *mut Isolate,
        literal: *const [i8; 5],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 5 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_60(
        isolate: *mut Isolate,
        literal: *const [i8; 60],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 60 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_64(
        isolate: *mut Isolate,
        literal: *const [i8; 64],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 64 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_66(
        isolate: *mut Isolate,
        literal: *const [i8; 66],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 66 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_6(
        isolate: *mut Isolate,
        literal: *const [i8; 6],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 6 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_7(
        isolate: *mut Isolate,
        literal: *const [i8; 7],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 7 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_8(
        isolate: *mut Isolate,
        literal: *const [i8; 8],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 8 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_9(
        isolate: *mut Isolate,
        literal: *const [i8; 9],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 9 - 1)
    }
}

// *
// Converts an object to a null-terminated UTF-8-encoded character array.
// Useful if you want to print the object.  If conversion to a string fails
// (e.g. due to an exception in the toString() method of the object) then the
// length() method returns 0 and the * operator returns NULL.
//
// WARNING: This will unconditionally copy the contents of the JavaScript
// string, and should be avoided in situations where performance is a concern.
// Consider using WriteUtf8() instead.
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
    pub unsafe fn as_view(this: *const Self) -> string_view {
        string_view::new_i8_ptr_usize((*this).str_, (*this).length_)
    }
}

// *
// Converts an object to a two-byte (UTF-16-encoded) string.
//
// If conversion to a string fails (eg. due to an exception in the toString()
// method of the object) then the length() method returns 0 and the * operator
// returns NULL.
//
// WARNING: This will unconditionally copy the contents of the JavaScript
// string, and should be avoided in situations where performance is a concern.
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

// *
// Returns a view onto a string's contents.
//
// WARNING: This does not copy the string's contents, and will therefore be
// invalidated if the GC can move the string while the ValueView is alive. It
// is therefore required that no GC or allocation can happen while there is an
// active ValueView. This requirement may be relaxed in the future.
//
// V8 strings are either encoded as one-byte or two-bytes per character.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__ValueView {
    pub flat_str_: Local_String_,
    pub data8_: *const u8,
    pub length_: u32,
    pub is_one_byte_: bool,
    pub pad_21: [u8; 3],
    // Avoid exposing the internal DisallowGarbageCollection scope.
    pub no_gc_debug_scope_: [i8; 4],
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
    // Zero-length string specialization (templated string size includes
    // terminator).
    #[inline]
    pub unsafe fn NewFromUtf8Literal_1(
        isolate: *mut Isolate,
        literal: *const [i8; 1],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::Empty(isolate)
    }
}

// *
// A JavaScript symbol (ECMA-262 edition 6)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbol {
    pub _empty: u8,
}

impl Symbol {
    #[inline(always)]
    pub unsafe fn Cast(data: *mut Data) -> *mut Self { data as *mut Self }
}

// *
// A JavaScript numeric value (either Number or BigInt).
// https://tc39.es/ecma262/#sec-numeric-types
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Numeric {
    pub _empty: u8,
}

// *
// A JavaScript number value (ECMA-262, 4.3.20)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Number {
    pub _empty: u8,
}

impl Number {
    #[inline(always)]
    pub unsafe fn New_i32(isolate: *mut Isolate, value: i32) -> Local_Number { Self::NewFromInt32(isolate, value) }

    #[inline(always)]
    pub unsafe fn New_u32(isolate: *mut Isolate, value: u32) -> Local_Number { Self::NewFromUint32(isolate, value) }

    #[inline(always)]
    pub unsafe fn Cast(data: *mut Data) -> *mut Self { data as *mut Self }
}

// *
// A JavaScript value representing a signed integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Integer {
    pub _empty: u8,
}

// *
// A JavaScript value representing a 32-bit signed integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32 {
    pub _empty: u8,
}

impl Int32 {
    #[inline(always)]
    pub unsafe fn Cast(data: *mut Data) -> *mut Self { data as *mut Self }
}

// *
// A JavaScript value representing a 32-bit unsigned integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32 {
    pub _empty: u8,
}

// *
// A JavaScript BigInt value (https://tc39.es/proposal-bigint)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt {
    pub _empty: u8,
}

impl String_ {
    #[inline(always)]
    pub unsafe fn Empty(isolate: *mut Isolate) -> Local_String_ {
        let slot = Internals::GetRootSlot(isolate, Internals::kEmptyStringRootIndex);
        Local_String_::FromSlot(slot)
    }

    // static
    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn ReadExternalStringResource(
        isolate: *mut Isolate,
        obj: usize,
    ) -> *mut String__ExternalStringResourceBase {
        // The resource field references a cppgc wrapper object (through the
        // CppHeapPointerTable when pointer compression is enabled), which in turn
        // holds the resource. The wrapper is nullptr if the type check fails.
        let wrapper = ReadCppHeapPointerField_void(
            isolate,
            obj,
            Internals::kStringResourceOffset,
            CppHeapPointerTagRange::new(cpp_heap_pointer_tag::kExternalStringResourceTag),
        ) as usize;
        if wrapper == kNullAddress {
            return std::ptr::null_mut::<String__ExternalStringResourceBase>();
        }
        *(wrapper.wrapping_add(Internals::kExternalStringResourceWrapperResourceOffset as usize)
            as *const *mut String__ExternalStringResourceBase)
    }

    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn GetExternalStringResource(this: *const Self) -> *mut String__ExternalStringResource {
        let obj = ValueHelper::ValueAsAddress_String_(this);
        let mut result = std::ptr::null_mut::<String__ExternalStringResource>();
        if Internals::IsExternalTwoByteString(Internals::GetInstanceType(obj)) {
            let isolate = Internals::GetCurrentIsolate();
            result = Self::ReadExternalStringResource(isolate, obj) as *mut String__ExternalStringResource;
        } else {
            result = Self::GetExternalStringResourceSlow(this);
        }
        result
    }

    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn GetExternalOneByteStringResource(this: *const Self) -> *const String__ExternalOneByteStringResource {
        let obj = ValueHelper::ValueAsAddress_String_(this);
        let mut result = std::ptr::null::<String__ExternalOneByteStringResource>();
        if Internals::IsExternalOneByteString(Internals::GetInstanceType(obj)) {
            let isolate = Internals::GetCurrentIsolate();
            result = Self::ReadExternalStringResource(isolate, obj) as *const String__ExternalOneByteStringResource;
        } else {
            result = Self::GetExternalOneByteStringResourceSlow(this);
        }
        result
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn GetExternalStringResourceBase_Isolate_ptr(
        this: *const Self,
        isolate: *mut Isolate,
        encoding_out: *mut String__Encoding,
    ) -> *mut String__ExternalStringResourceBase {
        let obj = ValueHelper::ValueAsAddress_String_(this);
        let type_: i32 = Internals::GetInstanceType(obj) & Internals::kStringRepresentationAndEncodingMask;
        *encoding_out = (type_ & Internals::kStringEncodingMask) as String__Encoding;
        let mut resource = std::ptr::null_mut::<String__ExternalStringResourceBase>();
        if type_ == Internals::kExternalOneByteRepresentationTag
            || type_ == Internals::kExternalTwoByteRepresentationTag
        {
            resource = Self::ReadExternalStringResource(isolate, obj);
        } else {
            resource = Self::GetExternalStringResourceBaseSlow(this, encoding_out);
        }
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

#[inline(always)]
pub unsafe fn Undefined(isolate: *mut Isolate) -> Local_Primitive {
    let slot = Internals::GetRootSlot(isolate, Internals::kUndefinedValueRootIndex);
    Local_Primitive::FromSlot(slot)
}

#[inline(always)]
pub unsafe fn Null(isolate: *mut Isolate) -> Local_Primitive {
    let slot = Internals::GetRootSlot(isolate, Internals::kNullValueRootIndex);
    Local_Primitive::FromSlot(slot)
}

#[inline(always)]
pub unsafe fn True(isolate: *mut Isolate) -> Local_Boolean {
    let slot = Internals::GetRootSlot(isolate, Internals::kTrueValueRootIndex);
    Local_Boolean::FromSlot(slot)
}

#[inline(always)]
pub unsafe fn False(isolate: *mut Isolate) -> Local_Boolean {
    let slot = Internals::GetRootSlot(isolate, Internals::kFalseValueRootIndex);
    Local_Boolean::FromSlot(slot)
}

impl Boolean {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: bool) -> Local_Boolean {
        if value { True(isolate) } else { False(isolate) }
    }
}
