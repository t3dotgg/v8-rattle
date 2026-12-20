// Copyright 2006-2013 the V8 project authors. All rights reserved.
// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/cpu/cpu.cc, src/base/cpu/cpu.h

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
    pub unsafe fn has_fpu(this: *const Self) -> bool { (*this).has_fpu }

    pub const UNKNOWN_CACHE_LINE_SIZE: i32 = 0;

    /// x86 features
    #[inline]
    pub unsafe fn has_cmov(this: *const Self) -> bool { (*this).has_cmov }

    #[inline]
    pub unsafe fn has_sahf(this: *const Self) -> bool { (*this).has_sahf }

    #[inline]
    pub unsafe fn has_mmx(this: *const Self) -> bool { (*this).has_mmx }

    #[inline]
    pub unsafe fn has_sse(this: *const Self) -> bool { (*this).has_sse }

    #[inline]
    pub unsafe fn has_sse2(this: *const Self) -> bool { (*this).has_sse2 }

    #[inline]
    pub unsafe fn has_sse3(this: *const Self) -> bool { (*this).has_sse3 }

    #[inline]
    pub unsafe fn has_ssse3(this: *const Self) -> bool { (*this).has_ssse3 }

    #[inline]
    pub unsafe fn has_sse41(this: *const Self) -> bool { (*this).has_sse41 }

    #[inline]
    pub unsafe fn has_sse42(this: *const Self) -> bool { (*this).has_sse42 }

    #[inline]
    pub unsafe fn has_osxsave(this: *const Self) -> bool { (*this).has_osxsave }

    #[inline]
    pub unsafe fn has_avx(this: *const Self) -> bool { (*this).has_avx }

    #[inline]
    pub unsafe fn has_avx2(this: *const Self) -> bool { (*this).has_avx2 }

    #[inline]
    pub unsafe fn has_avx_vnni(this: *const Self) -> bool { (*this).has_avx_vnni }

    #[inline]
    pub unsafe fn has_avx_vnni_int8(this: *const Self) -> bool { (*this).has_avx_vnni_int8 }

    #[inline]
    pub unsafe fn has_fma3(this: *const Self) -> bool { (*this).has_fma3 }

    #[inline]
    pub unsafe fn has_f16c(this: *const Self) -> bool { (*this).has_f16c }

    #[inline]
    pub unsafe fn has_bmi1(this: *const Self) -> bool { (*this).has_bmi1 }

    #[inline]
    pub unsafe fn has_bmi2(this: *const Self) -> bool { (*this).has_bmi2 }

    #[inline]
    pub unsafe fn has_lzcnt(this: *const Self) -> bool { (*this).has_lzcnt }

    #[inline]
    pub unsafe fn has_popcnt(this: *const Self) -> bool { (*this).has_popcnt }

    #[inline]
    pub unsafe fn has_avx10_1(this: *const Self) -> bool { (*this).has_avx10_1 }

    #[inline]
    pub unsafe fn is_atom(this: *const Self) -> bool { (*this).is_atom }

    #[inline]
    pub unsafe fn has_intel_jcc_erratum(this: *const Self) -> bool { (*this).has_intel_jcc_erratum }

    #[inline]
    pub unsafe fn has_cetss(this: *const Self) -> bool { (*this).has_cetss }

    #[inline]
    pub unsafe fn exposes_num_virtual_address_bits(this: *const Self) -> bool {
        (*this).num_virtual_address_bits != Self::UNKNOWN_NUM_VIRTUAL_ADDRESS_BITS
    }

    #[inline]
    // DCHECK(exposes_num_virtual_address_bits());
    pub unsafe fn num_virtual_address_bits(this: *const Self) -> i32 { (*this).num_virtual_address_bits }

    pub const UNKNOWN_NUM_VIRTUAL_ADDRESS_BITS: i32 = 0;

    #[inline]
    pub unsafe fn has_vfp3(this: *const Self) -> bool { (*this).has_vfp3 }

    #[inline]
    pub unsafe fn has_vfp3_d32(this: *const Self) -> bool { (*this).has_vfp3_d32 }

    pub const UNKNOWN_VLEN: u32 = 0;

    pub unsafe fn construct(this: *mut Self) {
        (*this).vendor = [0; 13];
        (*this).stepping = 0;
        (*this).model = 0;
        (*this).ext_model = 0;
        (*this).family = 0;
        (*this).ext_family = 0;
        (*this).type_ = 0;
        (*this).implementer = 0;
        (*this).architecture = 0;
        (*this).variant = -1;
        (*this).part = 0;
        (*this).icache_line_size = Self::UNKNOWN_CACHE_LINE_SIZE;
        (*this).dcache_line_size = Self::UNKNOWN_CACHE_LINE_SIZE;
        (*this).num_virtual_address_bits = Self::UNKNOWN_NUM_VIRTUAL_ADDRESS_BITS;
        (*this).has_fpu = false;
        (*this).has_cmov = false;
        (*this).has_sahf = false;
        (*this).has_mmx = false;
        (*this).has_sse = false;
        (*this).has_sse2 = false;
        (*this).has_sse3 = false;
        (*this).has_ssse3 = false;
        (*this).has_sse41 = false;
        (*this).has_sse42 = false;
        (*this).is_atom = false;
        (*this).has_intel_jcc_erratum = false;
        (*this).has_cetss = false;
        (*this).has_osxsave = false;
        (*this).has_avx = false;
        (*this).has_avx2 = false;
        (*this).has_avx_vnni = false;
        (*this).has_avx_vnni_int8 = false;
        (*this).has_fma3 = false;
        (*this).has_f16c = false;
        (*this).has_bmi1 = false;
        (*this).has_bmi2 = false;
        (*this).has_lzcnt = false;
        (*this).has_popcnt = false;
        (*this).has_apx_f = false;
        (*this).has_avx10_1 = false;
        (*this).has_idiva = false;
        (*this).has_neon = false;
        (*this).has_thumb2 = false;
        (*this).has_vfp = false;
        (*this).has_vfp3 = false;
        (*this).has_vfp3_d32 = false;
        (*this).has_jscvt = false;
        (*this).has_dot_prod = false;
        (*this).has_lse = false;
        (*this).has_mte = false;
        (*this).has_sha3 = false;
        (*this).has_pmull1q = false;
        (*this).has_fp16 = false;
        (*this).has_hbc = false;
        (*this).has_cssc = false;
        (*this).has_mops = false;
        (*this).has_sve = false;
        (*this).has_sve2 = false;
        (*this).has_svebitperm = false;
        (*this).has_lrcpc2 = false;
        (*this).is_fp64_mode = false;
        (*this).has_non_stop_time_stamp_counter = false;
        (*this).is_running_in_vm = false;
        (*this).has_msa = false;
        (*this).riscv_mmu = RVMMUMODE::RiscvSV48;
        (*this).vlen = Self::UNKNOWN_VLEN;
        (*this).has_rvv = false;
        (*this).has_zba = false;
        (*this).has_zbb = false;
        (*this).has_zbs = false;
        (*this).has_zfa = false;
        (*this).has_zfh = false;
        (*this).has_zvfh = false;
        (*this).has_rvc = false;
        (*this).has_lsx = false;
        (*this).has_lasx = false;
        rt::memcpy_inline(&raw mut (*this).vendor as *mut rt::c_void, c"Unknown".as_ptr() as *const rt::c_void, 8usize);
        Self::detect_features(this);
    }

    /// Get a lazily allocated instance of CPU as a fast path.
    pub unsafe fn get_instance() -> *const Self {
        if GET_INSTANCE_CPU_GUARD.begin() {
            Self::construct(GET_INSTANCE_CPU.start());
            GET_INSTANCE_CPU_GUARD.end();
        }
        GET_INSTANCE_CPU.p()
    }
}

pub static GET_INSTANCE_CPU: rt::Late<CPU> = rt::Late::zeroed();

pub static GET_INSTANCE_CPU_GUARD: rt::StaticGuard = rt::StaticGuard::new();
