// Copyright 2006-2013 the V8 project authors. All rights reserved.
// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/cpu/cpu.cc, src/base/cpu/cpu.h

use rt::{Place as _, Ptr, Text as _};

// This module contains the architecture-specific code. This make the rest of
// the code less dependent on differences between different processor
// architecture.
// The classes have the same definition for all architectures. The
// implementation for a particular architecture is put in cpu<arch>.cc.
// The build system then uses the implementation for the target architecture.

// ----------------------------------------------------------------------------
// CPU
//
// Query information about the processor.
//
// This class also has static methods for the architecture specific functions.
// Add methods here to cope with differences between the supported
// architectures. For each architecture the file cpu<arch>.cc contains the
// implementation of these static functions.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPU {
    pub vendor: [i8; 13],
    pub stepping: i32,
    pub model: i32,
    pub ext_model: i32,
    pub family: i32,
    pub ext_family: i32,
    pub type_: i32,
    pub implementer: i32,
    pub architecture: i32,
    pub variant: i32,
    pub part: i32,
    pub icache_line_size: i32,
    pub dcache_line_size: i32,
    pub num_virtual_address_bits: i32,
    pub has_fpu: bool,
    pub has_cmov: bool,
    pub has_sahf: bool,
    pub has_mmx: bool,
    pub has_sse: bool,
    pub has_sse2: bool,
    pub has_sse3: bool,
    pub has_ssse3: bool,
    pub has_sse41: bool,
    pub has_sse42: bool,
    pub is_atom: bool,
    pub has_intel_jcc_erratum: bool,
    pub has_cetss: bool,
    pub has_osxsave: bool,
    pub has_avx: bool,
    pub has_avx2: bool,
    pub has_avx_vnni: bool,
    pub has_avx_vnni_int8: bool,
    pub has_fma3: bool,
    pub has_f16c: bool,
    pub has_bmi1: bool,
    pub has_bmi2: bool,
    pub has_lzcnt: bool,
    pub has_popcnt: bool,
    pub has_apx_f: bool,
    pub has_avx10_1: bool,
    pub has_idiva: bool,
    pub has_neon: bool,
    pub has_thumb2: bool,
    pub has_vfp: bool,
    pub has_vfp3: bool,
    pub has_vfp3_d32: bool,
    pub has_jscvt: bool,
    pub has_dot_prod: bool,
    pub has_lse: bool,
    pub has_mte: bool,
    pub has_sha3: bool,
    pub has_pmull1q: bool,
    pub has_fp16: bool,
    pub has_hbc: bool,
    pub has_cssc: bool,
    pub has_mops: bool,
    pub has_sve: bool,
    pub has_sve2: bool,
    pub has_svebitperm: bool,
    pub has_lrcpc2: bool,
    pub is_fp64_mode: bool,
    pub has_non_stop_time_stamp_counter: bool,
    pub is_running_in_vm: bool,
    pub has_msa: bool,
    pub riscv_mmu: RVMMUMODE,
    pub vlen: u32,
    pub has_rvv: bool,
    pub has_zba: bool,
    pub has_zbb: bool,
    pub has_zbs: bool,
    pub has_zfa: bool,
    pub has_zfh: bool,
    pub has_zvfh: bool,
    pub has_rvc: bool,
    pub has_lsx: bool,
    pub has_lasx: bool,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RVMMUMODE {
    RiscvSV39,
    RiscvSV48,
    RiscvSV57,
}

impl CPU {
    /// General features
    #[inline]
    pub unsafe fn has_fpu(&self) -> bool { self.has_fpu }

    pub const UNKNOWN_CACHE_LINE_SIZE: i32 = 0;

    /// x86 features
    #[inline]
    pub unsafe fn has_cmov(&self) -> bool { self.has_cmov }

    #[inline]
    pub unsafe fn has_sahf(&self) -> bool { self.has_sahf }

    #[inline]
    pub unsafe fn has_mmx(&self) -> bool { self.has_mmx }

    #[inline]
    pub unsafe fn has_sse(&self) -> bool { self.has_sse }

    #[inline]
    pub unsafe fn has_sse2(&self) -> bool { self.has_sse2 }

    #[inline]
    pub unsafe fn has_sse3(&self) -> bool { self.has_sse3 }

    #[inline]
    pub unsafe fn has_ssse3(&self) -> bool { self.has_ssse3 }

    #[inline]
    pub unsafe fn has_sse41(&self) -> bool { self.has_sse41 }

    #[inline]
    pub unsafe fn has_sse42(&self) -> bool { self.has_sse42 }

    #[inline]
    pub unsafe fn has_osxsave(&self) -> bool { self.has_osxsave }

    #[inline]
    pub unsafe fn has_avx(&self) -> bool { self.has_avx }

    #[inline]
    pub unsafe fn has_avx2(&self) -> bool { self.has_avx2 }

    #[inline]
    pub unsafe fn has_avx_vnni(&self) -> bool { self.has_avx_vnni }

    #[inline]
    pub unsafe fn has_avx_vnni_int8(&self) -> bool { self.has_avx_vnni_int8 }

    #[inline]
    pub unsafe fn has_fma3(&self) -> bool { self.has_fma3 }

    #[inline]
    pub unsafe fn has_f16c(&self) -> bool { self.has_f16c }

    #[inline]
    pub unsafe fn has_bmi1(&self) -> bool { self.has_bmi1 }

    #[inline]
    pub unsafe fn has_bmi2(&self) -> bool { self.has_bmi2 }

    #[inline]
    pub unsafe fn has_lzcnt(&self) -> bool { self.has_lzcnt }

    #[inline]
    pub unsafe fn has_popcnt(&self) -> bool { self.has_popcnt }

    #[inline]
    pub unsafe fn has_avx10_1(&self) -> bool { self.has_avx10_1 }

    #[inline]
    pub unsafe fn is_atom(&self) -> bool { self.is_atom }

    #[inline]
    pub unsafe fn has_intel_jcc_erratum(&self) -> bool { self.has_intel_jcc_erratum }

    #[inline]
    pub unsafe fn has_cetss(&self) -> bool { self.has_cetss }

    #[inline]
    pub unsafe fn exposes_num_virtual_address_bits(&self) -> bool {
        self.num_virtual_address_bits != Self::UNKNOWN_NUM_VIRTUAL_ADDRESS_BITS
    }

    #[inline]
    // DCHECK(exposes_num_virtual_address_bits());
    pub unsafe fn num_virtual_address_bits(&self) -> i32 { self.num_virtual_address_bits }

    pub const UNKNOWN_NUM_VIRTUAL_ADDRESS_BITS: i32 = 0;

    #[inline]
    pub unsafe fn has_vfp3(&self) -> bool { self.has_vfp3 }

    #[inline]
    pub unsafe fn has_vfp3_d32(&self) -> bool { self.has_vfp3_d32 }

    pub const UNKNOWN_VLEN: u32 = 0;

    pub unsafe fn construct(&self) {
        self.m().vendor = [0; 13];
        self.m().stepping = 0;
        self.m().model = 0;
        self.m().ext_model = 0;
        self.m().family = 0;
        self.m().ext_family = 0;
        self.m().type_ = 0;
        self.m().implementer = 0;
        self.m().architecture = 0;
        self.m().variant = -1;
        self.m().part = 0;
        self.m().icache_line_size = Self::UNKNOWN_CACHE_LINE_SIZE;
        self.m().dcache_line_size = Self::UNKNOWN_CACHE_LINE_SIZE;
        self.m().num_virtual_address_bits = Self::UNKNOWN_NUM_VIRTUAL_ADDRESS_BITS;
        self.m().has_fpu = false;
        self.m().has_cmov = false;
        self.m().has_sahf = false;
        self.m().has_mmx = false;
        self.m().has_sse = false;
        self.m().has_sse2 = false;
        self.m().has_sse3 = false;
        self.m().has_ssse3 = false;
        self.m().has_sse41 = false;
        self.m().has_sse42 = false;
        self.m().is_atom = false;
        self.m().has_intel_jcc_erratum = false;
        self.m().has_cetss = false;
        self.m().has_osxsave = false;
        self.m().has_avx = false;
        self.m().has_avx2 = false;
        self.m().has_avx_vnni = false;
        self.m().has_avx_vnni_int8 = false;
        self.m().has_fma3 = false;
        self.m().has_f16c = false;
        self.m().has_bmi1 = false;
        self.m().has_bmi2 = false;
        self.m().has_lzcnt = false;
        self.m().has_popcnt = false;
        self.m().has_apx_f = false;
        self.m().has_avx10_1 = false;
        self.m().has_idiva = false;
        self.m().has_neon = false;
        self.m().has_thumb2 = false;
        self.m().has_vfp = false;
        self.m().has_vfp3 = false;
        self.m().has_vfp3_d32 = false;
        self.m().has_jscvt = false;
        self.m().has_dot_prod = false;
        self.m().has_lse = false;
        self.m().has_mte = false;
        self.m().has_sha3 = false;
        self.m().has_pmull1q = false;
        self.m().has_fp16 = false;
        self.m().has_hbc = false;
        self.m().has_cssc = false;
        self.m().has_mops = false;
        self.m().has_sve = false;
        self.m().has_sve2 = false;
        self.m().has_svebitperm = false;
        self.m().has_lrcpc2 = false;
        self.m().is_fp64_mode = false;
        self.m().has_non_stop_time_stamp_counter = false;
        self.m().is_running_in_vm = false;
        self.m().has_msa = false;
        self.m().riscv_mmu = RVMMUMODE::RiscvSV48;
        self.m().vlen = Self::UNKNOWN_VLEN;
        self.m().has_rvv = false;
        self.m().has_zba = false;
        self.m().has_zbb = false;
        self.m().has_zbs = false;
        self.m().has_zfa = false;
        self.m().has_zfh = false;
        self.m().has_zvfh = false;
        self.m().has_rvc = false;
        self.m().has_lsx = false;
        self.m().has_lasx = false;
        rt::memcpy_inline(self.vendor.p().cast::<rt::c_void>(), c"Unknown".p().cast::<rt::c_void>(), 8usize);
        self.detect_features();
    }

    /// Get a lazily allocated instance of CPU as a fast path.
    pub unsafe fn get_instance() -> Ptr<Self> {
        if GET_INSTANCE_CPU_GUARD.begin() {
            GET_INSTANCE_CPU.start().construct();
            GET_INSTANCE_CPU_GUARD.end();
        }
        GET_INSTANCE_CPU.p()
    }
}

pub static GET_INSTANCE_CPU: rt::Late<CPU> = rt::Late::zeroed();

pub static GET_INSTANCE_CPU_GUARD: rt::StaticGuard = rt::StaticGuard::new();
