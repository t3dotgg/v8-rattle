// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/serializable.cc, third_party/inspector_protocol/crdtp/serializable.h

use std::ptr;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{NewWithData, allocator, default_delete, make_unique_with_args_3, unique_ptr};
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

/// =============================================================================
/// Serializable - An object to be emitted as a sequence of bytes.
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializable {
    pub vptr: Ptr<rt::Table>,
}

impl Serializable {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(SERIALIZABLE_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn append_serialized(&self, out: Ptr<vector<u8, allocator<u8>>>) {
        ((*self.p().cast::<Ptr<SerializableVtable>>()).append_serialized)(self.p().raw(), out.raw())
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SerializableVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializableVtable {
    pub append_serialized: unsafe fn(*const Serializable, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut Serializable),
    pub delete: unsafe fn(*mut Serializable),
}

pub static SERIALIZABLE_VTABLE: rt::Const<(rt::VTable<SerializableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SerializableVtable {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl Serializable {
    // =============================================================================
    // Serializable - An object to be emitted as a sequence of bytes.
    // =============================================================================

    /// Convenience: Invokes |AppendSerialized| on an empty vector.
    pub unsafe fn serialize(&self, ret: Ptr<vector<u8, allocator<u8>>>) {
        *ret.m() = vector::new();
        let _out = rt::guard(ret);
        self.append_serialized(ret);
        core::mem::forget(_out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreSerialized {
    pub base: Serializable,
    pub bytes: vector<u8, allocator<u8>>,
}

rt::derives!(PreSerialized, base: Serializable);

impl PreSerialized {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PreSerializedVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PRE_SERIALIZED_VTABLE));
        self.bytes.destroy();
        Serializable::destroy(self);
    }

    #[inline]
    pub unsafe fn new(bytes: Ptr<vector<u8, allocator<u8>>>) -> Self {
        let mut this = Self { base: Serializable::new(), bytes: vector::new_move(bytes) };
        this.vptr = Ptr::new(rt::table!(PRE_SERIALIZED_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn append_serialized(&self, out: Ptr<vector<u8, allocator<u8>>>) {
        out.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
            __wrap_iter::from_ptr(out.end_mut()),
            self.bytes.begin(),
            self.bytes.end(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreSerializedVtable {
    pub append_serialized: unsafe fn(*const PreSerialized, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut PreSerialized),
    pub delete: unsafe fn(*mut PreSerialized),
}

pub static PRE_SERIALIZED_VTABLE: rt::Const<(rt::VTable<PreSerializedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PreSerializedVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(PreSerialized as NewWithData<vector<u8, allocator<u8>>>: new(bytes: Ptr<vector<u8, allocator<u8>>>) -> Self = Self::new);

impl Serializable {
    /// Wraps a vector of |bytes| into a Serializable for situations in which we
    /// eagerly serialize a structure.
    pub unsafe fn from(bytes: Ptr<vector<u8, allocator<u8>>>) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_3::<PreSerialized, _>(bytes)).0,
        ))
    }
}
