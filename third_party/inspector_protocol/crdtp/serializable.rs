// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/serializable.cc, third_party/inspector_protocol/crdtp/serializable.h

use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_u8_ptr;
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_PreSerialized_vector_u8_0, unique_ptr_Serializable};
use crate::src::copies::lib::__vector::vector::vector_u8;

impl Serializable {
    pub unsafe fn Serialize(ret: *mut vector_u8, this: *const Self) {
        *ret = vector_u8::new();
        let _out = rt::guard(ret);
        ((**(this as *const *const Serializable_vtable)).AppendSerialized)(this, ret);
        _out.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreSerialized_vtable {
    pub AppendSerialized: unsafe fn(*const PreSerialized, *mut vector_u8),
    pub destroy: unsafe fn(*mut PreSerialized),
    pub delete: unsafe fn(*mut PreSerialized),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreSerialized {
    pub base: Serializable,
    pub bytes_: vector_u8,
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
        vector_u8::dtor(&raw mut (*this).bytes_);
        Serializable::dtor(this as *mut Serializable);
    }

    #[inline]
    pub unsafe fn new(bytes: *mut vector_u8) -> Self {
        let mut this = Self { base: Serializable::new(), bytes_: vector_u8::new_vector_u8_ref(bytes) };
        this.base.vptr = &raw const PreSerialized_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn AppendSerialized(this: *const Self, out: *mut vector_u8) {
        vector_u8::insert___wrap_iter_const_u8_ptr_0(
            out,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(out)),
            vector_u8::begin_const(&raw const (*this).bytes_),
            vector_u8::end_const(&raw const (*this).bytes_),
        );
    }
}

impl Serializable {
    // static
    pub unsafe fn From(bytes: *mut vector_u8) -> unique_ptr_Serializable {
        unique_ptr_Serializable::new_PreSerialized_fd7d(&mut rt::scoped(make_unique_PreSerialized_vector_u8_0(bytes)).0)
    }
}

// =============================================================================
// Serializable - An object to be emitted as a sequence of bytes.
// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializable_vtable {
    pub AppendSerialized: unsafe fn(*const Serializable, *mut vector_u8),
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
