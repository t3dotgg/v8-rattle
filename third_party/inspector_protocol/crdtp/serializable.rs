// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/serializable.cc, third_party/inspector_protocol/crdtp/serializable.h

use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{Delete, NewWithData, allocator, default_delete, make_unique_with_args_move, unique_ptr};
use crate::lib::vector::vector;

/// =============================================================================
/// Serializable - An object to be emitted as a sequence of bytes.
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializable {
    pub vptr: *const rt::Table,
}

impl Serializable {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(SERIALIZABLE_VTABLE) } }

    #[inline(always)]
    pub unsafe fn append_serialized(this: *const Self, out: *mut vector<u8, allocator<u8>>) {
        ((**(this as *const *const SerializableVtable)).append_serialized)(this, out)
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SerializableVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
    type_info: std::ptr::null(),
    slots: SerializableVtable {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: Serializable::destroy,
        delete: |p0| unsafe {
            Serializable::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(Serializable as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Serializable {
    // =============================================================================
    // Serializable - An object to be emitted as a sequence of bytes.
    // =============================================================================

    /// Convenience: Invokes |AppendSerialized| on an empty vector.
    pub unsafe fn serialize(ret: *mut vector<u8, allocator<u8>>, this: *const Self) {
        *ret = vector::<u8, allocator<u8>>::new();
        let _out = rt::guard(ret);
        Self::append_serialized(this, ret);
        core::mem::forget(_out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreSerialized {
    pub base: Serializable,
    pub bytes: vector<u8, allocator<u8>>,
}

impl PreSerialized {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PreSerializedVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PRE_SERIALIZED_VTABLE);
        vector::<u8, allocator<u8>>::destroy(&raw mut (*this).bytes);
        Serializable::destroy(this as *mut Serializable);
    }
}

rt::forward!(PreSerialized as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PreSerialized {
    #[inline]
    pub unsafe fn new(bytes: *mut vector<u8, allocator<u8>>) -> Self {
        let mut this = Self { base: Serializable::new(), bytes: vector::<u8, allocator<u8>>::new_move(bytes) };
        this.base.vptr = rt::table!(PRE_SERIALIZED_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn append_serialized(this: *const Self, out: *mut vector<u8, allocator<u8>>) {
        vector::<u8, allocator<u8>>::insert_copy_with_last_str_wrap_iter_2(
            out,
            __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(out)),
            vector::<u8, allocator<u8>>::begin(&raw const (*this).bytes),
            vector::<u8, allocator<u8>>::end(&raw const (*this).bytes),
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
    type_info: std::ptr::null(),
    slots: PreSerializedVtable {
        append_serialized: PreSerialized::append_serialized,
        destroy: PreSerialized::destroy,
        delete: |p0| unsafe {
            PreSerialized::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(PreSerialized as NewWithData<vector<u8, allocator<u8>>>: new(bytes: *mut vector<u8, allocator<u8>>) -> Self = Self::new);

impl Serializable {
    /// Wraps a vector of |bytes| into a Serializable for situations in which we
    /// eagerly serialize a structure.
    pub unsafe fn from(bytes: *mut vector<u8, allocator<u8>>) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
            unique_ptr<PreSerialized, default_delete<PreSerialized>>,
            PreSerialized,
        >(&mut rt::scoped(make_unique_with_args_move::<vector<u8, allocator<u8>>, PreSerialized>(bytes)).0)
    }
}
