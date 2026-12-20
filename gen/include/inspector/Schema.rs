// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/include/inspector/Schema.h

use crate::gen_::include::inspector::Runtime::Exported;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

// ------------- Enums.

// ------------- Types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain {
    pub base: Exported,
}

impl Domain {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Exported::new() };
        this.base.vptr = rt::table!(DOMAIN_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DomainVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Exported::destroy(this as *mut Exported); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(Domain as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainVtable {
    pub append_serialized: unsafe fn(*const Domain, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut Domain),
    pub delete: unsafe fn(*mut Domain),
}

#[cfg(not(feature = "libv8.so"))]
pub static DOMAIN_VTABLE: rt::Const<(rt::VTable<DomainVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DomainVtable {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: Domain::destroy,
        delete: |p0| unsafe {
            Domain::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/gen/include/inspector/Schema.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
