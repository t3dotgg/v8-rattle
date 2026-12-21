// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/include/inspector/Schema.h

use std::ptr;
use crate::gen_::include::inspector::Runtime::Exported;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

// ------------- Enums.

// ------------- Types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain {
    pub base: Exported,
}

rt::derives!(Domain, base: Exported);

impl Domain {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Exported::new() };
        this.vptr = Ptr::new(rt::table!(DOMAIN_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DomainVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Exported::destroy(self); }
}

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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/gen/include/inspector/Schema.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
