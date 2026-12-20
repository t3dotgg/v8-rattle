// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/serializable.cc, third_party/inspector_protocol/crdtp/serializable.h

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::unique_ptr::unique_ptr_Serializable;
use crate::lib::__vector::vector::vector_JsType;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_PreSerialized_vector_u8_0;

impl Serializable {
    // =============================================================================
    // Serializable - An object to be emitted as a sequence of bytes.
    // =============================================================================

    /// Convenience: Invokes |AppendSerialized| on an empty vector.
    pub unsafe fn Serialize(ret: *mut vector_JsType, this: *const Self) {
        *ret = vector_JsType::new();
        let _out = rt::guard(ret);
        ((**(this as *const *const Serializable_vtable)).AppendSerialized)(this, ret);
        core::mem::forget(_out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreSerialized_vtable {
    pub AppendSerialized: unsafe fn(*const PreSerialized, *mut vector_JsType),
    pub destroy: unsafe fn(*mut PreSerialized),
    pub delete: unsafe fn(*mut PreSerialized),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreSerialized {
    pub base: Serializable,
    pub bytes_: vector_JsType,
}

pub static PreSerialized_VTABLE: rt::Const<(rt::VTable<PreSerialized_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PreSerialized_vtable {
        AppendSerialized: PreSerialized::AppendSerialized,
        destroy: PreSerialized::dtor,
        delete: |p0| unsafe {
            PreSerialized::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl PreSerialized {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const PreSerialized_VTABLE.0.0.slots as *const rt::Table;
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).bytes_);
        Serializable::dtor(this as *mut Serializable);
    }

    #[inline]
    pub unsafe fn new(bytes: *mut vector_JsType) -> Self {
        let mut this = Self { base: Serializable::new(), bytes_: vector_JsType::__Cr_new_T_8c437(bytes) };
        this.base.vptr = &raw const PreSerialized_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn AppendSerialized(this: *const Self, out: *mut vector_JsType) {
        vector_JsType::insert___wrap_iter_const_u8_ptr_0(
            out,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(out)),
            vector_JsType::begin_const(&raw const (*this).bytes_),
            vector_JsType::end_const(&raw const (*this).bytes_),
        );
    }
}

impl Serializable {
    /// Wraps a vector of |bytes| into a Serializable for situations in which we
    /// eagerly serialize a structure.
    pub unsafe fn From(bytes: *mut vector_JsType) -> unique_ptr_Serializable {
        unique_ptr_Serializable::__Cr_new_T_192_5224d::<PreSerialized>(
            &mut rt::scoped(make_unique_PreSerialized_vector_u8_0(bytes)).0,
        )
    }
}

/// =============================================================================
/// Serializable - An object to be emitted as a sequence of bytes.
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializable_vtable {
    pub AppendSerialized: unsafe fn(*const Serializable, *mut vector_JsType),
    pub destroy: unsafe fn(*mut Serializable),
    pub delete: unsafe fn(*mut Serializable),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializable {
    pub vptr: *const rt::Table,
}

pub static Serializable_VTABLE: rt::Const<(rt::VTable<Serializable_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Serializable_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: Serializable::dtor,
        delete: |p0| unsafe {
            Serializable::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Serializable {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Serializable_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}
