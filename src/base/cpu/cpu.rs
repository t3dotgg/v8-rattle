// Copyright 2006-2013 the V8 project authors. All rights reserved.
// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/cpu/cpu.cc, src/base/cpu/cpu.h

impl CPU {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vendor_ = [0; 13];
        (*this).stepping_ = 0;
        (*this).model_ = 0;
        (*this).ext_model_ = 0;
        (*this).family_ = 0;
        (*this).ext_family_ = 0;
        (*this).type_ = 0;
        (*this).implementer_ = 0;
        (*this).architecture_ = 0;
        (*this).variant_ = -1;
        (*this).part_ = 0;
        (*this).icache_line_size_ = Self::kUnknownCacheLineSize;
        (*this).dcache_line_size_ = Self::kUnknownCacheLineSize;
        (*this).num_virtual_address_bits_ = Self::kUnknownNumVirtualAddressBits;
        (*this).has_fpu_ = false;
        (*this).has_cmov_ = false;
        (*this).has_sahf_ = false;
        (*this).has_mmx_ = false;
        (*this).has_sse_ = false;
        (*this).has_sse2_ = false;
        (*this).has_sse3_ = false;
        (*this).has_ssse3_ = false;
        (*this).has_sse41_ = false;
        (*this).has_sse42_ = false;
        (*this).is_atom_ = false;
        (*this).has_intel_jcc_erratum_ = false;
        (*this).has_cetss_ = false;
        (*this).has_osxsave_ = false;
        (*this).has_avx_ = false;
        (*this).has_avx2_ = false;
        (*this).has_avx_vnni_ = false;
        (*this).has_avx_vnni_int8_ = false;
        (*this).has_fma3_ = false;
        (*this).has_f16c_ = false;
        (*this).has_bmi1_ = false;
        (*this).has_bmi2_ = false;
        (*this).has_lzcnt_ = false;
        (*this).has_popcnt_ = false;
        (*this).has_apx_f_ = false;
        (*this).has_avx10_1_ = false;
        (*this).has_idiva_ = false;
        (*this).has_neon_ = false;
        (*this).has_thumb2_ = false;
        (*this).has_vfp_ = false;
        (*this).has_vfp3_ = false;
        (*this).has_vfp3_d32_ = false;
        (*this).has_jscvt_ = false;
        (*this).has_dot_prod_ = false;
        (*this).has_lse_ = false;
        (*this).has_mte_ = false;
        (*this).has_sha3_ = false;
        (*this).has_pmull1q_ = false;
        (*this).has_fp16_ = false;
        (*this).has_hbc_ = false;
        (*this).has_cssc_ = false;
        (*this).has_mops_ = false;
        (*this).has_sve_ = false;
        (*this).has_sve2_ = false;
        (*this).has_svebitperm_ = false;
        (*this).has_lrcpc2_ = false;
        (*this).is_fp64_mode_ = false;
        (*this).has_non_stop_time_stamp_counter_ = false;
        (*this).is_running_in_vm_ = false;
        (*this).has_msa_ = false;
        (*this).riscv_mmu_ = cpu_rv_mmu_mode::kRiscvSV48;
        (*this).vlen_ = Self::kUnknownVlen;
        (*this).has_rvv_ = false;
        (*this).has_zba_ = false;
        (*this).has_zbb_ = false;
        (*this).has_zbs_ = false;
        (*this).has_zfa_ = false;
        (*this).has_zfh_ = false;
        (*this).has_zvfh_ = false;
        (*this).has_rvc_ = false;
        (*this).has_lsx_ = false;
        (*this).has_lasx_ = false;
        rt::memcpy_inline(
            &raw mut (*this).vendor_ as *mut rt::c_void,
            c"Unknown".as_ptr() as *const rt::c_void,
            8usize,
        );
        Self::DetectFeatures(this);
    }

    /// Get a lazily allocated instance of CPU as a fast path.
    pub unsafe fn GetInstance() -> *const Self {
        if CPU_GetInstance_cpu_guard.begin() {
            Self::ctor(CPU_GetInstance_cpu.start());
            CPU_GetInstance_cpu_guard.end();
        }
        CPU_GetInstance_cpu.p()
    }
}

pub static CPU_GetInstance_cpu: rt::Late<CPU> = rt::Late::zeroed();

pub static CPU_GetInstance_cpu_guard: rt::StaticGuard = rt::StaticGuard::new();

// This module contains the architecture-specific code. This make the rest of
// the code less dependent on differences between different processor
// architecture.
// The classes have the same definition for all architectures. The
// implementation for a particular architecture is put in cpu_<arch>.cc.
// The build system then uses the implementation for the target architecture.
//

// ----------------------------------------------------------------------------
// CPU
//
// Query information about the processor.
//
// This class also has static methods for the architecture specific functions.
// Add methods here to cope with differences between the supported
// architectures. For each architecture the file cpu_<arch>.cc contains the
// implementation of these static functions.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPU {
    pub vendor_: [i8; 13],
    pub stepping_: i32,
    pub model_: i32,
    pub ext_model_: i32,
    pub family_: i32,
    pub ext_family_: i32,
    pub type_: i32,
    pub implementer_: i32,
    pub architecture_: i32,
    pub variant_: i32,
    pub part_: i32,
    pub icache_line_size_: i32,
    pub dcache_line_size_: i32,
    pub num_virtual_address_bits_: i32,
    pub has_fpu_: bool,
    pub has_cmov_: bool,
    pub has_sahf_: bool,
    pub has_mmx_: bool,
    pub has_sse_: bool,
    pub has_sse2_: bool,
    pub has_sse3_: bool,
    pub has_ssse3_: bool,
    pub has_sse41_: bool,
    pub has_sse42_: bool,
    pub is_atom_: bool,
    pub has_intel_jcc_erratum_: bool,
    pub has_cetss_: bool,
    pub has_osxsave_: bool,
    pub has_avx_: bool,
    pub has_avx2_: bool,
    pub has_avx_vnni_: bool,
    pub has_avx_vnni_int8_: bool,
    pub has_fma3_: bool,
    pub has_f16c_: bool,
    pub has_bmi1_: bool,
    pub has_bmi2_: bool,
    pub has_lzcnt_: bool,
    pub has_popcnt_: bool,
    pub has_apx_f_: bool,
    pub has_avx10_1_: bool,
    pub has_idiva_: bool,
    pub has_neon_: bool,
    pub has_thumb2_: bool,
    pub has_vfp_: bool,
    pub has_vfp3_: bool,
    pub has_vfp3_d32_: bool,
    pub has_jscvt_: bool,
    pub has_dot_prod_: bool,
    pub has_lse_: bool,
    pub has_mte_: bool,
    pub has_sha3_: bool,
    pub has_pmull1q_: bool,
    pub has_fp16_: bool,
    pub has_hbc_: bool,
    pub has_cssc_: bool,
    pub has_mops_: bool,
    pub has_sve_: bool,
    pub has_sve2_: bool,
    pub has_svebitperm_: bool,
    pub has_lrcpc2_: bool,
    pub is_fp64_mode_: bool,
    pub has_non_stop_time_stamp_counter_: bool,
    pub is_running_in_vm_: bool,
    pub has_msa_: bool,
    pub riscv_mmu_: CPU_RV_MMU_MODE,
    pub vlen_: u32,
    pub has_rvv_: bool,
    pub has_zba_: bool,
    pub has_zbb_: bool,
    pub has_zbs_: bool,
    pub has_zfa_: bool,
    pub has_zfh_: bool,
    pub has_zvfh_: bool,
    pub has_rvc_: bool,
    pub has_lsx_: bool,
    pub has_lasx_: bool,
}

impl CPU {
    /// General features
    #[inline]
    pub unsafe fn has_fpu(this: *const Self) -> bool { (*this).has_fpu_ }

    pub const kUnknownCacheLineSize: i32 = 0;

    /// x86 features
    #[inline]
    pub unsafe fn has_cmov(this: *const Self) -> bool { (*this).has_cmov_ }

    #[inline]
    pub unsafe fn has_sahf(this: *const Self) -> bool { (*this).has_sahf_ }

    #[inline]
    pub unsafe fn has_mmx(this: *const Self) -> bool { (*this).has_mmx_ }

    #[inline]
    pub unsafe fn has_sse(this: *const Self) -> bool { (*this).has_sse_ }

    #[inline]
    pub unsafe fn has_sse2(this: *const Self) -> bool { (*this).has_sse2_ }

    #[inline]
    pub unsafe fn has_sse3(this: *const Self) -> bool { (*this).has_sse3_ }

    #[inline]
    pub unsafe fn has_ssse3(this: *const Self) -> bool { (*this).has_ssse3_ }

    #[inline]
    pub unsafe fn has_sse41(this: *const Self) -> bool { (*this).has_sse41_ }

    #[inline]
    pub unsafe fn has_sse42(this: *const Self) -> bool { (*this).has_sse42_ }

    #[inline]
    pub unsafe fn has_osxsave(this: *const Self) -> bool { (*this).has_osxsave_ }

    #[inline]
    pub unsafe fn has_avx(this: *const Self) -> bool { (*this).has_avx_ }

    #[inline]
    pub unsafe fn has_avx2(this: *const Self) -> bool { (*this).has_avx2_ }

    #[inline]
    pub unsafe fn has_avx_vnni(this: *const Self) -> bool { (*this).has_avx_vnni_ }

    #[inline]
    pub unsafe fn has_avx_vnni_int8(this: *const Self) -> bool { (*this).has_avx_vnni_int8_ }

    #[inline]
    pub unsafe fn has_fma3(this: *const Self) -> bool { (*this).has_fma3_ }

    #[inline]
    pub unsafe fn has_f16c(this: *const Self) -> bool { (*this).has_f16c_ }

    #[inline]
    pub unsafe fn has_bmi1(this: *const Self) -> bool { (*this).has_bmi1_ }

    #[inline]
    pub unsafe fn has_bmi2(this: *const Self) -> bool { (*this).has_bmi2_ }

    #[inline]
    pub unsafe fn has_lzcnt(this: *const Self) -> bool { (*this).has_lzcnt_ }

    #[inline]
    pub unsafe fn has_popcnt(this: *const Self) -> bool { (*this).has_popcnt_ }

    #[inline]
    pub unsafe fn has_avx10_1(this: *const Self) -> bool { (*this).has_avx10_1_ }

    #[inline]
    pub unsafe fn is_atom(this: *const Self) -> bool { (*this).is_atom_ }

    #[inline]
    pub unsafe fn has_intel_jcc_erratum(this: *const Self) -> bool { (*this).has_intel_jcc_erratum_ }

    #[inline]
    pub unsafe fn has_cetss(this: *const Self) -> bool { (*this).has_cetss_ }

    #[inline]
    pub unsafe fn exposes_num_virtual_address_bits(this: *const Self) -> bool {
        (*this).num_virtual_address_bits_ != Self::kUnknownNumVirtualAddressBits
    }

    #[inline]
    pub unsafe fn num_virtual_address_bits(this: *const Self) -> i32 { (*this).num_virtual_address_bits_ }

    pub const kUnknownNumVirtualAddressBits: i32 = 0;

    #[inline]
    pub unsafe fn has_vfp3(this: *const Self) -> bool { (*this).has_vfp3_ }

    #[inline]
    pub unsafe fn has_vfp3_d32(this: *const Self) -> bool { (*this).has_vfp3_d32_ }
}

pub type CPU_RV_MMU_MODE = i32;
pub mod cpu_rv_mmu_mode {
    pub const kRiscvSV39: i32 = 0;
    pub const kRiscvSV48: i32 = 1;
    pub const kRiscvSV57: i32 = 2;
}

impl CPU {
    pub const kUnknownVlen: u32 = 0;
}
