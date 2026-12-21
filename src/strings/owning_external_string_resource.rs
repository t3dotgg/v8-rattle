// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/owning-external-string-resource.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder,
};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, make_unique_for_overwrite};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use rt::{Place as _, Ptr, Text as _};

// A simple implementation of an external string resource that uniquely owns the
// string buffer.
//
// In fuzzing builds with memory corruption API, allocates the buffer from
// ExternalStringsCage.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base> {
    pub base: Base,
    pub length: usize,
    pub storage: UniquePtrArray<DefaultDeleteArray<[CharT; 0]>, CharT>,
    pub _of: PhantomData<FlatStringCharT>,
}

rt::derives!([CharT: Copy, FlatStringCharT: Copy, Base: Copy] OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>, base: Base);

pub type OwningExternalOneByteStringResource = OwningExternalStringResourceImpl<i8, u8, ExternalOneByteStringResource>;

pub type OwningExternalStringResource = OwningExternalStringResourceImpl<u16, u16, ExternalStringResource>;

impl OwningExternalOneByteStringResource {
    #[inline]
    pub unsafe fn from_string(source: Tagged<String>) -> Self {
        let mut this = Self {
            base: ExternalOneByteStringResource::new(),
            length: source.length() as usize,
            storage: rt::room!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE));
        this.storage = Self::create_uninitialized_storage(this.length);
        String::write_to_flat::<u8>(source, this.storage.get().cast(), 0, this.length as u32);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE));
        self.storage.destroy();
        ExternalOneByteStringResource::destroy(self);
    }
}

impl OwningExternalStringResource {
    #[inline]
    pub unsafe fn from_string(source: Tagged<String>) -> Self {
        let mut this = Self {
            base: ExternalStringResource::new(),
            length: source.length() as usize,
            storage: rt::room!(UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(OWNING_EXTERNAL_STRING_RESOURCE_IMPL_U16_VTABLE));
        this.storage = Self::create_uninitialized_storage(this.length);
        String::write_to_flat(source, this.storage.get(), 0, this.length as u32);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(OWNING_EXTERNAL_STRING_RESOURCE_IMPL_U16_VTABLE));
        self.storage.destroy();
        ExternalStringResource::destroy(self);
    }
}

impl<CharT: Copy, FlatStringCharT: Copy, Base: Copy> OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>>>()).delete)(
            self.p().raw(),
        )
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<CharT> { self.storage.get() }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }

    #[inline]
    pub unsafe fn create_uninitialized_storage(length: usize) -> UniquePtrArray<DefaultDeleteArray<[CharT; 0]>, CharT> {
        make_unique_for_overwrite(length)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base> {
    pub destroy: unsafe fn(*mut OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub delete: unsafe fn(*mut OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub is_cacheable: unsafe fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>) -> bool,
    pub unaccount: unsafe fn(*mut OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>, *mut Isolate),
    pub estimate_memory_usage:
        unsafe fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(
        *const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>,
        *mut SharedMemoryUsageRecorder,
    ),
    pub dispose: unsafe fn(*mut OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub lock: unsafe fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub unlock: unsafe fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub data: unsafe fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>) -> *const CharT,
    pub length: unsafe fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>) -> usize,
    pub _of: PhantomData<FlatStringCharT>,
}

pub type OwningExternalOneByteStringResourceVtable =
    OwningExternalStringResourceImplVtable<i8, u8, ExternalOneByteStringResource>;

#[cfg(not(feature = "libv8.so"))]
pub static OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE: rt::Const<(
    rt::VTable<OwningExternalOneByteStringResourceVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OwningExternalOneByteStringResourceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
        unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
        estimate_memory_usage: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage() },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
        },
        dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
        lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
        unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
        data: |p0| unsafe { (*p0).data().raw() as *const i8 },
        length: |p0| unsafe { (*p0).length() },
        _of: PhantomData,
    },
},));

pub type OwningExternalStringResourceVtable = OwningExternalStringResourceImplVtable<u16, u16, ExternalStringResource>;

#[cfg(not(feature = "libv8.so"))]
pub static OWNING_EXTERNAL_STRING_RESOURCE_IMPL_U16_VTABLE: rt::Const<(
    rt::VTable<OwningExternalStringResourceVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OwningExternalStringResourceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
        unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
        estimate_memory_usage: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage() },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
        },
        dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
        lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
        unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
        data: |p0| unsafe { (*p0).data().raw() as *const u16 },
        length: |p0| unsafe { (*p0).length() },
        _of: PhantomData,
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/strings/owning_external_string_resource.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
