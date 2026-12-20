// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/access.h

use crate::lib::__ranges::iota_view::{iota_view_i32_i32, iota_view_i32_i32___iterator};
use crate::src::base::vector::{Vector_ValueNode_ptr, Vector_const_LoopInfo};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::ic::stub_cache::StubCache_Entry;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler_ExitEdge;
use crate::src::zone::zone_containers::{IntVector, ZoneVector_ExitEdge, internal_ZoneVector_LoopInfo_d2fd3};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __begin___fn {
    pub _empty: u8,
}

impl __begin___fn {
    #[inline]
    pub unsafe fn call_isize_4(self, __t: *mut [isize; 4]) -> *mut isize { (__t as *mut isize).add(0) }

    #[inline]
    pub unsafe fn call_Entry_1024(self, __t: *mut [StubCache_Entry; 1024]) -> *mut StubCache_Entry {
        (__t as *mut StubCache_Entry).add(0)
    }

    #[inline]
    pub unsafe fn call_Entry_4096(self, __t: *mut [StubCache_Entry; 4096]) -> *mut StubCache_Entry {
        (__t as *mut StubCache_Entry).add(0)
    }

    #[inline]
    pub unsafe fn call_Vector_const_LoopInfo_ref(self, __t: Vector_const_LoopInfo) -> *const LoopInfo { __t.begin() }

    #[inline]
    pub unsafe fn call_ZoneVector_ExitEdge_ref(
        self,
        __t: *const ZoneVector_ExitEdge,
    ) -> *const MaglevLoopPeeler_ExitEdge {
        ZoneVector_ExitEdge::begin_const(__t)
    }

    #[inline]
    pub unsafe fn call_iota_view_i32_i32_ref(self, __t: iota_view_i32_i32) -> iota_view_i32_i32___iterator {
        __t.begin()
    }

    #[inline]
    pub unsafe fn call_Vector_ValueNode_ptr_ref(self, __t: Vector_ValueNode_ptr) -> *mut *mut ValueNode { __t.begin() }

    #[inline]
    pub unsafe fn call_IntVector_ref(self, __t: *mut IntVector) -> *mut i32 { IntVector::begin(__t) }

    #[inline]
    pub unsafe fn call_ZoneVector_LoopInfo_ref(self, __t: *mut internal_ZoneVector_LoopInfo_d2fd3) -> *mut LoopInfo {
        internal_ZoneVector_LoopInfo_d2fd3::begin(__t)
    }
}

pub const begin: __begin___fn = __begin___fn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __end___fn {
    pub _empty: u8,
}

impl __end___fn {
    #[inline]
    pub unsafe fn call_isize_4(self, __t: *mut [isize; 4]) -> *mut isize { (__t as *mut isize).add(4) }

    #[inline]
    pub unsafe fn call_Entry_1024(self, __t: *mut [StubCache_Entry; 1024]) -> *mut StubCache_Entry {
        (__t as *mut StubCache_Entry).add(1024)
    }

    #[inline]
    pub unsafe fn call_Entry_4096(self, __t: *mut [StubCache_Entry; 4096]) -> *mut StubCache_Entry {
        (__t as *mut StubCache_Entry).add(4096)
    }

    #[inline]
    pub unsafe fn call_Vector_const_LoopInfo_ref(self, __t: Vector_const_LoopInfo) -> *const LoopInfo { __t.end() }

    #[inline]
    pub unsafe fn call_ZoneVector_ExitEdge_ref(
        self,
        __t: *const ZoneVector_ExitEdge,
    ) -> *const MaglevLoopPeeler_ExitEdge {
        ZoneVector_ExitEdge::end_const(__t)
    }

    #[inline]
    pub unsafe fn call_iota_view_i32_i32_ref(self, __t: iota_view_i32_i32) -> iota_view_i32_i32___iterator { __t.end() }

    #[inline]
    pub unsafe fn call_Vector_ValueNode_ptr_ref(self, __t: Vector_ValueNode_ptr) -> *mut *mut ValueNode { __t.end() }

    #[inline]
    pub unsafe fn call_IntVector_ref(self, __t: *mut IntVector) -> *mut i32 { IntVector::end(__t) }

    #[inline]
    pub unsafe fn call_ZoneVector_LoopInfo_ref(self, __t: *mut internal_ZoneVector_LoopInfo_d2fd3) -> *mut LoopInfo {
        internal_ZoneVector_LoopInfo_d2fd3::end(__t)
    }
}

pub const end: __end___fn = __end___fn { _empty: 0 };
