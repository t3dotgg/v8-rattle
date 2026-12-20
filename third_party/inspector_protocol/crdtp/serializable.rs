// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/serializable.cc, third_party/inspector_protocol/crdtp/serializable.h

use crate::experimental::redline::engine::amplifier::New;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrPreSerialized, UniquePtrSerializable, make_unique_with_args_move};
use crate::lib::vector::VectorWasmType;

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
    pub unsafe fn new() -> Self { Self { vptr: &raw const SERIALIZABLE_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializableVtable {
    pub append_serialized: unsafe fn(*const Serializable, *mut VectorWasmType),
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

impl Serializable {
    // =============================================================================
    // Serializable - An object to be emitted as a sequence of bytes.
    // =============================================================================

    /// Convenience: Invokes |AppendSerialized| on an empty vector.
    pub unsafe fn serialize(ret: *mut VectorWasmType, this: *const Self) {
        *ret = VectorWasmType::new();
        let _out = rt::guard(ret);
        ((**(this as *const *const SerializableVtable)).append_serialized)(this, ret);
        core::mem::forget(_out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreSerialized {
    pub base: Serializable,
    pub bytes: VectorWasmType,
}

impl PreSerialized {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PRE_SERIALIZED_VTABLE.0.0.slots as *const rt::Table;
        VectorWasmType::destroy(&raw mut (*this).bytes);
        Serializable::destroy(this as *mut Serializable);
    }

    #[inline]
    pub unsafe fn new(bytes: *mut VectorWasmType) -> Self {
        let mut this = Self { base: Serializable::new(), bytes: VectorWasmType::new_move(bytes) };
        this.base.vptr = &raw const PRE_SERIALIZED_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn append_serialized(this: *const Self, out: *mut VectorWasmType) {
        VectorWasmType::insert_with_last_str___wrap_iter_2(
            out,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(out)),
            VectorWasmType::begin_const(&raw const (*this).bytes),
            VectorWasmType::end_const(&raw const (*this).bytes),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreSerializedVtable {
    pub append_serialized: unsafe fn(*const PreSerialized, *mut VectorWasmType),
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

impl New<VectorWasmType> for PreSerialized {
    #[inline(always)]
    unsafe fn new(bytes: *mut VectorWasmType) -> Self { PreSerialized::new(bytes) }
}

impl Serializable {
    /// Wraps a vector of |bytes| into a Serializable for situations in which we
    /// eagerly serialize a structure.
    pub unsafe fn from(bytes: *mut VectorWasmType) -> UniquePtrSerializable {
        UniquePtrSerializable::from_unique_ptr::<UniquePtrPreSerialized, PreSerialized>(
            &mut rt::scoped(make_unique_with_args_move::<VectorWasmType, PreSerialized>(bytes)).0,
        )
    }
}
