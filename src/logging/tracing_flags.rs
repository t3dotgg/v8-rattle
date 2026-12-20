// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/tracing-flags.cc, src/logging/tracing-flags.h

use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};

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
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*GC_STATS.p()).base.base,
            MEMORY_ORDER_RELAXED,
        ) != 0
    }

    #[inline]
    pub unsafe fn is_ic_stats_enabled() -> bool {
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*IC_STATS.p()).base.base,
            MEMORY_ORDER_RELAXED,
        ) != 0
    }

    #[inline]
    pub unsafe fn is_zone_stats_enabled() -> bool {
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*ZONE_STATS.p()).base.base,
            MEMORY_ORDER_RELAXED,
        ) != 0
    }
}

pub static RUNTIME_STATS: rt::Global<atomic<u32, AtomicBaseTrue<u32>>> = rt::Global::zeroed();

pub static TRACING_FLAGS_GC: rt::Global<atomic<u32, AtomicBaseTrue<u32>>> = rt::Global::zeroed();

pub static GC_STATS: rt::Global<atomic<u32, AtomicBaseTrue<u32>>> = rt::Global::zeroed();

pub static IC_STATS: rt::Global<atomic<u32, AtomicBaseTrue<u32>>> = rt::Global::zeroed();

pub static ZONE_STATS: rt::Global<atomic<u32, AtomicBaseTrue<u32>>> = rt::Global::zeroed();
