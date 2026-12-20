// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/cpu/cpu-x86.cc

use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::src::base::cpu::cpu::CPU;

// Define __cpuid() for non-MSVC libraries.

#[inline(always)]
pub unsafe fn __cpuid(cpu_info: *mut i32, info_type: i32) {
    let registers1 = rt::cpuid(info_type as u32, 0u32);
    *cpu_info.add(0) = registers1[0] as i32;
    *cpu_info.add(1) = registers1[1] as i32;
    *cpu_info.add(2) = registers1[2] as i32;
    *cpu_info.add(3) = registers1[3] as i32;
}

#[inline(always)]
pub unsafe fn __cpuidex(cpu_info: *mut i32, info_type: i32, sub_info_type: i32) {
    let registers1 = rt::cpuid(info_type as u32, sub_info_type as u32);
    *cpu_info.add(0) = registers1[0] as i32;
    *cpu_info.add(1) = registers1[1] as i32;
    *cpu_info.add(2) = registers1[2] as i32;
    *cpu_info.add(3) = registers1[3] as i32;
}

impl CPU {
    pub unsafe fn DetectFeatures(this: *mut Self) {
        let mut cpu_info = rt::room!([i32; 4]);
        // __cpuid with an InfoType argument of 0 returns the number of
        // valid Ids in CPUInfo[0] and the CPU identification string in
        // the other three array elements. The CPU identification string is
        // not in linear order. The code below arranges the information
        // in a human readable form. The human readable order is CPUInfo[1] |
        // CPUInfo[3] | CPUInfo[2]. CPUInfo[2] and CPUInfo[3] are swapped
        // before using memcpy to copy these three array elements to cpu_string.
        __cpuid(&raw mut cpu_info as *mut i32, 0);
        let num_ids = cpu_info[0] as u32;
        __Cr_swap_T_T_41_4e003::<i32>(&raw mut cpu_info[2], &raw mut cpu_info[3]);
        rt::memcpy_inline(
            &raw mut (*this).vendor_ as *mut rt::c_void,
            (&raw mut cpu_info as *mut i32).add(1) as *const rt::c_void,
            12usize,
        );
        (*this).vendor_[12] = 0;
        // Interpret CPU feature information.
        if num_ids > 0 {
            __cpuid(&raw mut cpu_info as *mut i32, 1);
            let mut cpu_info70: [i32; 4] = [0, 0, 0, 0];
            let mut cpu_info71: [i32; 4] = [0, 0, 0, 0];
            if num_ids >= 7 {
                __cpuid(&raw mut cpu_info70 as *mut i32, 7);
                // Check the maximum input value for supported leaf 7 sub-leaves
                if cpu_info70[0] >= 1 {
                    __cpuidex(&raw mut cpu_info71 as *mut i32, 7, 1);
                }
            }
            (*this).stepping_ = cpu_info[0] & 0xF;
            (*this).model_ = ((cpu_info[0] >> 4) & 0xF).wrapping_add((cpu_info[0] >> 12) & 0xF0);
            (*this).family_ = (cpu_info[0] >> 8) & 0xF;
            (*this).type_ = (cpu_info[0] >> 12) & 3;
            (*this).ext_model_ = (cpu_info[0] >> 16) & 0xF;
            (*this).ext_family_ = (cpu_info[0] >> 20) & 0xFF;
            (*this).has_fpu_ = (cpu_info[3] & 1) != 0;
            (*this).has_cmov_ = (cpu_info[3] & 0x00008000) != 0;
            (*this).has_mmx_ = (cpu_info[3] & 0x00800000) != 0;
            (*this).has_sse_ = (cpu_info[3] & 0x02000000) != 0;
            (*this).has_sse2_ = (cpu_info[3] & 0x04000000) != 0;
            (*this).has_sse3_ = (cpu_info[2] & 1) != 0;
            (*this).has_ssse3_ = (cpu_info[2] & 0x00000200) != 0;
            (*this).has_sse41_ = (cpu_info[2] & 0x00080000) != 0;
            (*this).has_sse42_ = (cpu_info[2] & 0x00100000) != 0;
            (*this).has_popcnt_ = (cpu_info[2] & 0x00800000) != 0;
            (*this).has_osxsave_ = (cpu_info[2] & 0x08000000) != 0;
            (*this).has_avx_ = (cpu_info[2] & 0x10000000) != 0;
            (*this).has_avx2_ = (cpu_info70[1] & 0x00000020) != 0;
            (*this).has_avx_vnni_ = (cpu_info71[0] & 0x00000010) != 0;
            (*this).has_avx_vnni_int8_ = (cpu_info71[3] & 0x00000010) != 0;
            (*this).has_fma3_ = (cpu_info[2] & 0x00001000) != 0;
            (*this).has_f16c_ = (cpu_info[2] & 0x20000000) != 0;
            (*this).has_apx_f_ = (cpu_info71[3] & 0x00200000) != 0;
            if (cpu_info71[3] & 0x00080000) != 0 && num_ids >= 0x24 {
                let mut cpu_info24: [i32; 4] = [0, 0, 0, 0];
                __cpuid(&raw mut cpu_info24 as *mut i32, 0x24);
                (*this).has_avx10_1_ = (cpu_info24[1] & 0xff) >= 1;
            }
            // CET shadow stack feature flag. See
            // https://en.wikipedia.org/wiki/CPUID#EAX=7,_ECX=0:_Extended_Features
            (*this).has_cetss_ = (cpu_info70[2] & 0x00000080) != 0;
            // "Hypervisor Present Bit: Bit 31 of ECX of CPUID leaf 0x1."
            // See https://lwn.net/Articles/301888/
            // This is checking for any hypervisor. Hypervisors may choose not to
            // announce themselves. Hypervisors trap CPUID and sometimes return
            // different results to underlying hardware.
            (*this).is_running_in_vm_ = (cpu_info[2] & i32::MIN) != 0;
            if (*this).family_ == 6 {
                match (*this).model_ {
                    // SLT
                    // SLM
                    // AMT
                    28 | 38 | 54 | 39 | 53 | 55 | 74 | 77 | 76 | 110 => {
                        (*this).is_atom_ = true;
                    }
                    _ => {}
                }
                // CPUs that are affected by Intel JCC erratum:
                // https://www.intel.com/content/dam/support/us/en/documents/processors/mitigations-jump-conditional-code-erratum.pdf
                match (*this).model_ {
                    78 => {
                        (*this).has_intel_jcc_erratum_ = (*this).stepping_ == 3;
                    }
                    85 => {
                        (*this).has_intel_jcc_erratum_ = (*this).stepping_ == 4 || (*this).stepping_ == 7;
                    }
                    94 => {
                        (*this).has_intel_jcc_erratum_ = (*this).stepping_ == 3;
                    }
                    142 => {
                        (*this).has_intel_jcc_erratum_ = (*this).stepping_ == 9
                            || (*this).stepping_ == 0xA
                            || (*this).stepping_ == 0xB
                            || (*this).stepping_ == 0xC;
                    }
                    158 => {
                        (*this).has_intel_jcc_erratum_ = (*this).stepping_ == 9
                            || (*this).stepping_ == 0xA
                            || (*this).stepping_ == 0xB
                            || (*this).stepping_ == 0xD;
                    }
                    166 => {
                        (*this).has_intel_jcc_erratum_ = (*this).stepping_ == 0;
                    }
                    174 => {
                        (*this).has_intel_jcc_erratum_ = (*this).stepping_ == 0xA;
                    }
                    _ => {}
                }
            }
        }
        // There are separate feature flags for VEX-encoded GPR instructions.
        if num_ids >= 7 {
            __cpuid(&raw mut cpu_info as *mut i32, 7);
            (*this).has_bmi1_ = (cpu_info[1] & 8) != 0;
            (*this).has_bmi2_ = (cpu_info[1] & 0x00000100) != 0;
        }
        // Query extended IDs.
        __cpuid(&raw mut cpu_info as *mut i32, i32::MIN);
        let num_ext_ids = cpu_info[0] as u32;
        // Interpret extended CPU feature information.
        if num_ext_ids > 0x80000000 {
            __cpuid(&raw mut cpu_info as *mut i32, -2147483647);
            (*this).has_lzcnt_ = (cpu_info[2] & 0x00000020) != 0;
            // SAHF must be probed in long mode.
            (*this).has_sahf_ = (cpu_info[2] & 1) != 0;
        }
        // Check if CPU has non stoppable time stamp counter.
        let parameter_containing_non_stop_time_stamp_counter: u32 = 0x80000007;
        if num_ext_ids >= parameter_containing_non_stop_time_stamp_counter {
            __cpuid(&raw mut cpu_info as *mut i32, parameter_containing_non_stop_time_stamp_counter as i32);
            (*this).has_non_stop_time_stamp_counter_ = (cpu_info[3] & (1 << 8)) != 0;
        }
        let virtual_physical_address_bits: u32 = 0x80000008;
        if num_ext_ids >= virtual_physical_address_bits {
            __cpuid(&raw mut cpu_info as *mut i32, virtual_physical_address_bits as i32);
            (*this).num_virtual_address_bits_ = (cpu_info[0] >> 8) & 0xff;
        }
        // This logic is replicated from cpu.cc present in chromium.src
        if !(*this).has_non_stop_time_stamp_counter_ && (*this).is_running_in_vm_ {
            let mut cpu_info_hv: [i32; 4] = [0; 4];
            __cpuid(&raw mut cpu_info_hv as *mut i32, 0x40000000);
            // Micr
            // osof
            if cpu_info_hv[1] == 0x7263694D && cpu_info_hv[2] == 0x666F736F && cpu_info_hv[3] == 0x76482074 {
                // t Hv
                // If CPUID says we have a variant TSC and a hypervisor has identified
                // itself and the hypervisor says it is Microsoft Hyper-V, then treat
                // TSC as invariant.
                //
                // Microsoft Hyper-V hypervisor reports variant TSC as there are some
                // scenarios (eg. VM live migration) where the TSC is variant, but for
                // our purposes we can treat it as invariant.
                (*this).has_non_stop_time_stamp_counter_ = true;
            }
        }
    }
}
