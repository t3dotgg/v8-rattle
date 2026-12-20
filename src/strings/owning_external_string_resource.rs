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
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_80a71, make_unique_for_overwrite, unique_ptr_i8_array, unique_ptr_u16_array,
};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};

// A simple implementation of an external string resource that uniquely owns the
// string buffer.
//
// In fuzzing builds with memory corruption API, allocates the buffer from
// ExternalStringsCage.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base> {
    pub base: Base,
    pub length_: usize,
    pub storage_: __Cr_unique_ptr_80a71<[CharT; 0], *mut CharT>,
    pub _of: std::marker::PhantomData<FlatStringCharT>,
}

pub type OwningExternalOneByteStringResource =
    OwningExternalStringResourceImpl<i8, u8, String__ExternalOneByteStringResource>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningExternalStringResourceImpl_vtable<CharT, FlatStringCharT, Base> {
    pub destroy: unsafe fn(*mut OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub delete: unsafe fn(*mut OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub IsCacheable: unsafe fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>) -> bool,
    pub Unaccount: unsafe fn(*mut OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub Lock: unsafe fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub Unlock: unsafe fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub data: unsafe fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>) -> *const CharT,
    pub length: unsafe fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>) -> usize,
    pub _of: std::marker::PhantomData<FlatStringCharT>,
}

pub type OwningExternalOneByteStringResource_vtable =
    OwningExternalStringResourceImpl_vtable<i8, u8, String__ExternalOneByteStringResource>;

pub static OwningExternalOneByteStringResource_VTABLE: rt::Const<(
    rt::VTable<OwningExternalOneByteStringResource_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OwningExternalOneByteStringResource_vtable {
        destroy: OwningExternalOneByteStringResource::internal_dtor_bb9ca,
        delete: |p0| unsafe {
            OwningExternalOneByteStringResource::internal_dtor_bb9ca(p0);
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
        data: OwningExternalOneByteStringResource::internal_data_const_64b4e,
        length: OwningExternalOneByteStringResource::internal_length_const_38349,
        _of: std::marker::PhantomData,
    },
},));

pub type OwningExternalStringResource = OwningExternalStringResourceImpl<u16, u16, String__ExternalStringResource>;

pub type OwningExternalStringResource_vtable =
    OwningExternalStringResourceImpl_vtable<u16, u16, String__ExternalStringResource>;

pub static OwningExternalStringResource_VTABLE: rt::Const<(rt::VTable<OwningExternalStringResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OwningExternalStringResource_vtable {
            destroy: OwningExternalStringResource::internal_dtor_0adca,
            delete: |p0| unsafe {
                OwningExternalStringResource::internal_dtor_0adca(p0);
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
            data: OwningExternalStringResource::internal_data_const_8dd42,
            length: OwningExternalStringResource::internal_length_const_bce0a,
            _of: std::marker::PhantomData,
        },
    },));

impl OwningExternalOneByteStringResource {
    #[inline]
    pub unsafe fn internal_new_Tagged_String__f68d0(source: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> Self {
        let mut this = Self {
            base: String__ExternalOneByteStringResource::new(),
            length_: String_::length(source.op_arrow()) as usize,
            storage_: rt::room!(unique_ptr_i8_array),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const OwningExternalOneByteStringResource_VTABLE.0.0.slots as *const rt::Table;
        this.storage_ = Self::CreateUninitializedStorage(this.length_);
        String_::WriteToFlat_u8(source, this.storage_.get() as *mut u8, 0, this.length_ as u32);
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_bb9ca(this: *mut Self) {
        (*this).base.base.vptr = &raw const OwningExternalOneByteStringResource_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_i8_array::__Cr_dtor_1d923(&raw mut (*this).storage_);
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn internal_data_const_64b4e(this: *const Self) -> *const i8 { (*this).storage_.get() }

    #[inline]
    pub unsafe fn internal_length_const_38349(this: *const Self) -> usize { (*this).length_ }
}

impl OwningExternalStringResource {
    #[inline]
    pub unsafe fn internal_new_Tagged_String__2aa78(source: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> Self {
        let mut this = Self {
            base: String__ExternalStringResource::new(),
            length_: String_::length(source.op_arrow()) as usize,
            storage_: rt::room!(unique_ptr_u16_array),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const OwningExternalStringResource_VTABLE.0.0.slots as *const rt::Table;
        this.storage_ = Self::CreateUninitializedStorage(this.length_);
        String_::WriteToFlat_u16(source, this.storage_.get(), 0, this.length_ as u32);
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_0adca(this: *mut Self) {
        (*this).base.base.vptr = &raw const OwningExternalStringResource_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_u16_array::__Cr_dtor_1d923(&raw mut (*this).storage_);
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }

    #[inline]
    pub unsafe fn internal_data_const_8dd42(this: *const Self) -> *const u16 { (*this).storage_.get() }

    #[inline]
    pub unsafe fn internal_length_const_bce0a(this: *const Self) -> usize { (*this).length_ }
}

impl<CharT: Copy, FlatStringCharT: Copy, Base: Copy> OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base> {
    #[inline]
    pub unsafe fn CreateUninitializedStorage(length: usize) -> __Cr_unique_ptr_80a71<[CharT; 0], *mut CharT> {
        make_unique_for_overwrite::<CharT>(length)
    }
}
