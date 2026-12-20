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
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler_ExitEdge;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __begin___fn {
    pub _empty: u8,
}

impl __begin___fn {
    #[inline]
    pub unsafe fn call<_Tp: Copy, const _Np: usize>(self, __t: *mut [_Tp; _Np]) -> *mut _Tp { (__t as *mut _Tp).add(0) }

    #[inline]
    pub unsafe fn call_73<T: Copy>(self, __t: *mut ZoneVector<T>) -> *mut T { ZoneVector::<T>::begin(__t) }

    #[inline]
    pub unsafe fn call_Vector_const_LoopInfo_ref(self, __t: base_Vector_d161b<LoopInfo>) -> *const LoopInfo {
        __t.begin()
    }

    #[inline]
    pub unsafe fn call_ZoneVector_ExitEdge_ref(
        self,
        __t: *const ZoneVector<MaglevLoopPeeler_ExitEdge>,
    ) -> *const MaglevLoopPeeler_ExitEdge {
        ZoneVector::<MaglevLoopPeeler_ExitEdge>::begin_const(__t)
    }

    #[inline]
    pub unsafe fn call_iota_view_i32_i32_ref(self, __t: iota_view_i32_i32) -> iota_view_i32_i32___iterator {
        __t.begin()
    }

    #[inline]
    pub unsafe fn call_Vector_ValueNode_ptr_ref(self, __t: base_Vector_02473<*mut ValueNode>) -> *mut *mut ValueNode {
        __t.begin()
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
    pub unsafe fn call<_Tp: Copy, const _Np: usize>(self, __t: *mut [_Tp; _Np]) -> *mut _Tp {
        (__t as *mut _Tp).add(_Np)
    }

    #[inline]
    pub unsafe fn call_130<T: Copy>(self, __t: *mut ZoneVector<T>) -> *mut T { ZoneVector::<T>::end(__t) }

    #[inline]
    pub unsafe fn call_Vector_const_LoopInfo_ref(self, __t: base_Vector_d161b<LoopInfo>) -> *const LoopInfo {
        __t.end()
    }

    #[inline]
    pub unsafe fn call_ZoneVector_ExitEdge_ref(
        self,
        __t: *const ZoneVector<MaglevLoopPeeler_ExitEdge>,
    ) -> *const MaglevLoopPeeler_ExitEdge {
        ZoneVector::<MaglevLoopPeeler_ExitEdge>::end_const(__t)
    }

    #[inline]
    pub unsafe fn call_iota_view_i32_i32_ref(self, __t: iota_view_i32_i32) -> iota_view_i32_i32___iterator { __t.end() }

    #[inline]
    pub unsafe fn call_Vector_ValueNode_ptr_ref(self, __t: base_Vector_02473<*mut ValueNode>) -> *mut *mut ValueNode {
        __t.end()
    }
}

pub const end: __end___fn = __end___fn { _empty: 0 };
