// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/tracing-flags.cc, src/logging/tracing-flags.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_ForceState_0};
use crate::lib::__atomic::memory_order::memory_order_relaxed;

pub static TracingFlags_runtime_stats: rt::Global<__Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>> =
    rt::Global::zeroed();

pub static TracingFlags_gc: rt::Global<__Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>> = rt::Global::zeroed();

pub static TracingFlags_gc_stats: rt::Global<__Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>> =
    rt::Global::zeroed();

pub static TracingFlags_ic_stats: rt::Global<__Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>> =
    rt::Global::zeroed();

pub static TracingFlags_zone_stats: rt::Global<__Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>> =
    rt::Global::zeroed();

// This struct contains a set of flags that can be modified from multiple
// threads at runtime unlike the normal v8_flags.-like flags which are not
// modified after V8 instance is initialized.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingFlags {
    pub _empty: u8,
}

impl TracingFlags {
    #[inline]
    pub unsafe fn is_gc_stats_enabled() -> bool {
        __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*TracingFlags_gc_stats.p()).base.base,
            memory_order_relaxed,
        ) != 0
    }

    #[inline]
    pub unsafe fn is_ic_stats_enabled() -> bool {
        __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*TracingFlags_ic_stats.p()).base.base,
            memory_order_relaxed,
        ) != 0
    }

    #[inline]
    pub unsafe fn is_zone_stats_enabled() -> bool {
        __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*TracingFlags_zone_stats.p()).base.base,
            memory_order_relaxed,
        ) != 0
    }
}
