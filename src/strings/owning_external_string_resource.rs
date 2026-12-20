// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/owning-external-string-resource.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder,
};
use crate::lib::memory::{UniquePtrArrayDefaultDelete, UniquePtrI8Array, UniquePtrU16ArrayU16, make_unique_for_overwrite};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;

// A simple implementation of an external string resource that uniquely owns the
// string buffer.
//
// In fuzzing builds with memory corruption API, allocates the buffer from
// ExternalStringsCage.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base> {
    pub base: Base,
    pub length: usize,
    pub storage: UniquePtrArrayDefaultDelete<[CharT; 0], *mut CharT>,
    pub _of: std::marker::PhantomData<FlatStringCharT>,
}

pub type OwningExternalStringResourceImplI8 =
    OwningExternalStringResourceImplVtable<i8, u8, ExternalOneByteStringResource>;

pub type OwningExternalStringResourceImplU16 = OwningExternalStringResourceImplVtable<u16, u16, ExternalStringResource>;

impl OwningExternalStringResourceImplI8 {
    #[inline]
    pub unsafe fn from_string(source: Tagged<String>) -> Self {
        let mut this = Self {
            base: ExternalOneByteStringResource::new(),
            length: String::length(source.arrow()) as usize,
            storage: rt::room!(UniquePtrI8Array),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE.0.0.slots as *const rt::Table;
        this.storage = Self::create_uninitialized_storage(this.length);
        String::write_to_flat::<u8>(source, this.storage.get() as *mut u8, 0, this.length as u32);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrI8Array::destroy(&raw mut (*this).storage);
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).storage.get() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }
}

impl OwningExternalStringResourceImplU16 {
    #[inline]
    pub unsafe fn from_string(source: Tagged<String>) -> Self {
        let mut this = Self {
            base: ExternalStringResource::new(),
            length: String::length(source.arrow()) as usize,
            storage: rt::room!(UniquePtrU16ArrayU16),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const OWNING_EXTERNAL_STRING_RESOURCE_IMPL_U16_VTABLE.0.0.slots as *const rt::Table;
        this.storage = Self::create_uninitialized_storage(this.length);
        String::write_to_flat::<u16>(source, this.storage.get(), 0, this.length as u32);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const OWNING_EXTERNAL_STRING_RESOURCE_IMPL_U16_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrU16ArrayU16::destroy(&raw mut (*this).storage);
        ExternalStringResource::destroy(this as *mut ExternalStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).storage.get() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }
}

impl<CharT: Copy, FlatStringCharT: Copy, Base: Copy>
    OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>
{
    #[inline]
    pub unsafe fn create_uninitialized_storage(length: usize) -> UniquePtrArrayDefaultDelete<[CharT; 0], *mut CharT> {
        make_unique_for_overwrite::<CharT>(length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningExternalStringResourceImplVtable_2<CharT, FlatStringCharT, Base> {
    pub destroy: unsafe fn(*mut OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>),
    pub delete: unsafe fn(*mut OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>),
    pub is_cacheable: unsafe fn(*const OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>) -> bool,
    pub unaccount: unsafe fn(*mut OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>, *mut Isolate),
    pub estimate_memory_usage:
        unsafe fn(*const OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(
        *const OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>,
        *mut SharedMemoryUsageRecorder,
    ),
    pub dispose: unsafe fn(*mut OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>),
    pub lock: unsafe fn(*const OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>),
    pub unlock: unsafe fn(*const OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>),
    pub data: unsafe fn(*const OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>) -> *const CharT,
    pub length: unsafe fn(*const OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base>) -> usize,
    pub _of: std::marker::PhantomData<FlatStringCharT>,
}

pub type OwningExternalStringResourceImplVtableI8 =
    OwningExternalStringResourceImplVtable_2<i8, u8, ExternalOneByteStringResource>;

pub static OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE: rt::Const<(
    rt::VTable<OwningExternalStringResourceImplVtableI8>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OwningExternalStringResourceImplVtableI8 {
        destroy: OwningExternalStringResourceImplI8::destroy,
        delete: |p0| unsafe {
            OwningExternalStringResourceImplI8::destroy(p0);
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
        data: OwningExternalStringResourceImplI8::data,
        length: OwningExternalStringResourceImplI8::length,
        _of: std::marker::PhantomData,
    },
},));

pub type OwningExternalStringResourceImplVtableU16 =
    OwningExternalStringResourceImplVtable_2<u16, u16, ExternalStringResource>;

pub static OWNING_EXTERNAL_STRING_RESOURCE_IMPL_U16_VTABLE: rt::Const<(
    rt::VTable<OwningExternalStringResourceImplVtableU16>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OwningExternalStringResourceImplVtableU16 {
        destroy: OwningExternalStringResourceImplU16::destroy,
        delete: |p0| unsafe {
            OwningExternalStringResourceImplU16::destroy(p0);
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
        data: OwningExternalStringResourceImplU16::data,
        length: OwningExternalStringResourceImplU16::length,
        _of: std::marker::PhantomData,
    },
},));
