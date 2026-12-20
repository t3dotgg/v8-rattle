// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/owning-external-string-resource.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{
    String__ExternalOneByteStringResource, String__ExternalStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_u16_array_96984, make_unique_for_overwrite_i8_array_0, make_unique_for_overwrite_u16_array_0,
};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_String_;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningExternalOneByteStringResource {
    pub base: String__ExternalOneByteStringResource,
    pub length_: usize,
    pub storage_: unique_ptr_i8_array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningExternalOneByteStringResource_vtable {
    pub destroy: unsafe fn(*mut OwningExternalOneByteStringResource),
    pub delete: unsafe fn(*mut OwningExternalOneByteStringResource),
    pub IsCacheable: unsafe fn(*const OwningExternalOneByteStringResource) -> bool,
    pub Unaccount: unsafe fn(*mut OwningExternalOneByteStringResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const OwningExternalOneByteStringResource) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const OwningExternalOneByteStringResource,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut OwningExternalOneByteStringResource),
    pub Lock: unsafe fn(*const OwningExternalOneByteStringResource),
    pub Unlock: unsafe fn(*const OwningExternalOneByteStringResource),
    pub data: unsafe fn(*const OwningExternalOneByteStringResource) -> *const i8,
    pub length: unsafe fn(*const OwningExternalOneByteStringResource) -> usize,
}

pub static OwningExternalOneByteStringResource_VTABLE: rt::Const<(
    rt::VTable<OwningExternalOneByteStringResource_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OwningExternalOneByteStringResource_vtable {
        destroy: OwningExternalOneByteStringResource::dtor,
        delete: |p0| unsafe {
            OwningExternalOneByteStringResource::dtor(p0);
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
        data: OwningExternalOneByteStringResource::data,
        length: OwningExternalOneByteStringResource::length,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningExternalStringResource {
    pub base: String__ExternalStringResource,
    pub length_: usize,
    pub storage_: __Cr_unique_ptr_u16_array_96984,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningExternalStringResource_vtable {
    pub destroy: unsafe fn(*mut OwningExternalStringResource),
    pub delete: unsafe fn(*mut OwningExternalStringResource),
    pub IsCacheable: unsafe fn(*const OwningExternalStringResource) -> bool,
    pub Unaccount: unsafe fn(*mut OwningExternalStringResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const OwningExternalStringResource) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const OwningExternalStringResource,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut OwningExternalStringResource),
    pub Lock: unsafe fn(*const OwningExternalStringResource),
    pub Unlock: unsafe fn(*const OwningExternalStringResource),
    pub data: unsafe fn(*const OwningExternalStringResource) -> *const u16,
    pub length: unsafe fn(*const OwningExternalStringResource) -> usize,
}

pub static OwningExternalStringResource_VTABLE: rt::Const<(rt::VTable<OwningExternalStringResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OwningExternalStringResource_vtable {
            destroy: OwningExternalStringResource::dtor,
            delete: |p0| unsafe {
                OwningExternalStringResource::dtor(p0);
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
            data: OwningExternalStringResource::data,
            length: OwningExternalStringResource::length,
        },
    },));

impl OwningExternalOneByteStringResource {
    #[inline]
    pub unsafe fn new_Tagged_String_(source: Tagged_String_) -> Self {
        let mut this = Self {
            base: String__ExternalOneByteStringResource::new(),
            length_: String_::length(source.op_arrow()) as usize,
            storage_: rt::room!(unique_ptr_i8_array),
        };
        this.base.base.vptr = &raw const OwningExternalOneByteStringResource_VTABLE.0.0.slots as *const rt::Table;
        this.storage_ = Self::CreateUninitializedStorage(this.length_);
        String_::WriteToFlat_u8(source, this.storage_.get() as *mut u8, 0, this.length_ as u32);
        this
    }
}

impl OwningExternalStringResource {
    #[inline]
    pub unsafe fn new(source: Tagged_String_) -> Self {
        let mut this = Self {
            base: String__ExternalStringResource::new(),
            length_: String_::length(source.op_arrow()) as usize,
            storage_: rt::room!(__Cr_unique_ptr_u16_array_96984),
        };
        this.base.base.vptr = &raw const OwningExternalStringResource_VTABLE.0.0.slots as *const rt::Table;
        this.storage_ = Self::CreateUninitializedStorage(this.length_);
        String_::WriteToFlat_u16(source, this.storage_.get(), 0, this.length_ as u32);
        this
    }
}

impl OwningExternalOneByteStringResource {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const OwningExternalOneByteStringResource_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_i8_array::dtor(&raw mut (*this).storage_);
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }
}

impl OwningExternalStringResource {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const OwningExternalStringResource_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_u16_array_96984::dtor(&raw mut (*this).storage_);
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }
}

impl OwningExternalOneByteStringResource {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).storage_.get() }
}

impl OwningExternalStringResource {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).storage_.get() }
}

impl OwningExternalOneByteStringResource {
    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }
}

impl OwningExternalStringResource {
    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }
}

impl OwningExternalOneByteStringResource {
    #[inline]
    pub unsafe fn CreateUninitializedStorage(length: usize) -> unique_ptr_i8_array {
        make_unique_for_overwrite_i8_array_0(length)
    }
}

impl OwningExternalStringResource {
    #[inline]
    pub unsafe fn CreateUninitializedStorage(length: usize) -> __Cr_unique_ptr_u16_array_96984 {
        make_unique_for_overwrite_u16_array_0(length)
    }
}
