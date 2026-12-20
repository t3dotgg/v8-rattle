// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/owning-external-string-resource.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder,
};
use crate::lib::memory::{UniquePtrArray_2, make_unique_for_overwrite};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;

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
    pub storage: UniquePtrArray_2<[CharT; 0], *mut CharT>,
    pub _of: std::marker::PhantomData<FlatStringCharT>,
}

pub type OwningExternalOneByteStringResource = OwningExternalStringResourceImpl<i8, u8, ExternalOneByteStringResource>;

pub type OwningExternalStringResource = OwningExternalStringResourceImpl<u16, u16, ExternalStringResource>;

impl OwningExternalOneByteStringResource {
    #[inline]
    pub unsafe fn from_string(source: Tagged<String>) -> Self {
        let mut this = Self {
            base: ExternalOneByteStringResource::new(),
            length: String::length(source.arrow()) as usize,
            storage: rt::room!(UniquePtrArray_2<[i8; 0], *mut i8>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE);
        this.storage = Self::create_uninitialized_storage(this.length);
        String::write_to_flat::<u8>(source, this.storage.get() as *mut u8, 0, this.length as u32);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE);
        UniquePtrArray_2::<[i8; 0], *mut i8>::destroy(&raw mut (*this).storage);
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).storage.get() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }
}

impl OwningExternalStringResource {
    #[inline]
    pub unsafe fn from_string(source: Tagged<String>) -> Self {
        let mut this = Self {
            base: ExternalStringResource::new(),
            length: String::length(source.arrow()) as usize,
            storage: rt::room!(UniquePtrArray_2<[u16; 0], *mut u16>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(OWNING_EXTERNAL_STRING_RESOURCE_IMPL_U16_VTABLE);
        this.storage = Self::create_uninitialized_storage(this.length);
        String::write_to_flat::<u16>(source, this.storage.get(), 0, this.length as u32);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(OWNING_EXTERNAL_STRING_RESOURCE_IMPL_U16_VTABLE);
        UniquePtrArray_2::<[u16; 0], *mut u16>::destroy(&raw mut (*this).storage);
        ExternalStringResource::destroy(this as *mut ExternalStringResource);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).storage.get() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }
}

impl<CharT: Copy, FlatStringCharT: Copy, Base: Copy> OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>)).delete)(this)
    }

    #[inline]
    pub unsafe fn create_uninitialized_storage(length: usize) -> UniquePtrArray_2<[CharT; 0], *mut CharT> {
        make_unique_for_overwrite::<CharT>(length)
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
    pub _of: std::marker::PhantomData<FlatStringCharT>,
}

pub type OwningExternalOneByteStringResourceVtable =
    OwningExternalStringResourceImplVtable<i8, u8, ExternalOneByteStringResource>;

#[cfg(not(feature = "libv8.so"))]
pub static OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE: rt::Const<(
    rt::VTable<OwningExternalOneByteStringResourceVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OwningExternalOneByteStringResourceVtable {
        destroy: OwningExternalOneByteStringResource::destroy,
        delete: |p0| unsafe {
            OwningExternalOneByteStringResource::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_cacheable: |p0| unsafe { ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase) },
        unaccount: |p0, p1| unsafe { ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1) },
        estimate_memory_usage: |p0| unsafe {
            ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
        },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
        },
        dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
        lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
        unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
        data: OwningExternalOneByteStringResource::data,
        length: OwningExternalOneByteStringResource::length,
        _of: std::marker::PhantomData,
    },
},));

pub type OwningExternalStringResourceVtable = OwningExternalStringResourceImplVtable<u16, u16, ExternalStringResource>;

#[cfg(not(feature = "libv8.so"))]
pub static OWNING_EXTERNAL_STRING_RESOURCE_IMPL_U16_VTABLE: rt::Const<(
    rt::VTable<OwningExternalStringResourceVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OwningExternalStringResourceVtable {
        destroy: OwningExternalStringResource::destroy,
        delete: |p0| unsafe {
            OwningExternalStringResource::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_cacheable: |p0| unsafe { ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase) },
        unaccount: |p0, p1| unsafe { ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1) },
        estimate_memory_usage: |p0| unsafe {
            ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
        },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
        },
        dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
        lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
        unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
        data: OwningExternalStringResource::data,
        length: OwningExternalStringResource::length,
        _of: std::marker::PhantomData,
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/strings/owning_external_string_resource.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
