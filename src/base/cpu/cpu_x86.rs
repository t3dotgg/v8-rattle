// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/cpu/cpu-x86.cc

use crate::lib::utility::swap_mut;
use crate::src::base::cpu::cpu::CPU;
use rt::{Place as _, Ptr, Text as _};

// Define __cpuid() for non-MSVC libraries.

#[inline(always)]
pub unsafe fn __cpuid(cpu_info: Ptr<i32>, info_type: i32) {
    let registers = rt::cpuid(info_type as u32, 0u32);
    *cpu_info.add(0).m() = registers[0] as i32;
    *cpu_info.add(1).m() = registers[1] as i32;
    *cpu_info.add(2).m() = registers[2] as i32;
    *cpu_info.add(3).m() = registers[3] as i32;
}

#[inline(always)]
pub unsafe fn __cpuidex(cpu_info: Ptr<i32>, info_type: i32, sub_info_type: i32) {
    let registers = rt::cpuid(info_type as u32, sub_info_type as u32);
    *cpu_info.add(0).m() = registers[0] as i32;
    *cpu_info.add(1).m() = registers[1] as i32;
    *cpu_info.add(2).m() = registers[2] as i32;
    *cpu_info.add(3).m() = registers[3] as i32;
}

impl CPU {
    pub unsafe fn detect_features(&self) {
        let mut cpu_info = rt::room!([i32; 4]);
        // __cpuid with an InfoType argument of 0 returns the number of
        // valid Ids in CPUInfo[0] and the CPU identification string in
        // the other three array elements. The CPU identification string is
        // not in linear order. The code below arranges the information
        // in a human readable form. The human readable order is CPUInfo[1] |
        // CPUInfo[3] | CPUInfo[2]. CPUInfo[2] and CPUInfo[3] are swapped
        // before using memcpy to copy these three array elements to cpu_string.
        __cpuid(cpu_info.p().cast(), 0);
        let num_ids = cpu_info[0] as u32;
        swap_mut(cpu_info[2].p(), cpu_info[3].p());
        rt::memcpy_inline(
            self.vendor.p().cast::<rt::c_void>(),
            cpu_info.p().cast::<i32>().add(1).cast::<rt::c_void>(),
            12usize,
        );
        self.m().vendor[12] = 0;
        // Interpret CPU feature information.
        if num_ids > 0 {
            __cpuid(cpu_info.p().cast(), 1);
            let mut cpu_info70: [i32; 4] = [0; 4];
            let mut cpu_info71: [i32; 4] = [0; 4];
            if num_ids >= 7 {
                __cpuid(cpu_info70.p().cast(), 7);
                // Check the maximum input value for supported leaf 7 sub-leaves
                if cpu_info70[0] >= 1 {
                    __cpuidex(cpu_info71.p().cast(), 7, 1);
                }
            }
            self.m().stepping = cpu_info[0] & 0xF;
            self.m().model = ((cpu_info[0] >> 4) & 0xF) + ((cpu_info[0] >> 12) & 0xF0);
            self.m().family = (cpu_info[0] >> 8) & 0xF;
            self.m().type_ = (cpu_info[0] >> 12) & 3;
            self.m().ext_model = (cpu_info[0] >> 16) & 0xF;
            self.m().ext_family = (cpu_info[0] >> 20) & 0xFF;
            self.m().has_fpu = (cpu_info[3] & 1) != 0;
            self.m().has_cmov = (cpu_info[3] & 0x00008000) != 0;
            self.m().has_mmx = (cpu_info[3] & 0x00800000) != 0;
            self.m().has_sse = (cpu_info[3] & 0x02000000) != 0;
            self.m().has_sse2 = (cpu_info[3] & 0x04000000) != 0;
            self.m().has_sse3 = (cpu_info[2] & 1) != 0;
            self.m().has_ssse3 = (cpu_info[2] & 0x00000200) != 0;
            self.m().has_sse41 = (cpu_info[2] & 0x00080000) != 0;
            self.m().has_sse42 = (cpu_info[2] & 0x00100000) != 0;
            self.m().has_popcnt = (cpu_info[2] & 0x00800000) != 0;
            self.m().has_osxsave = (cpu_info[2] & 0x08000000) != 0;
            self.m().has_avx = (cpu_info[2] & 0x10000000) != 0;
            self.m().has_avx2 = (cpu_info70[1] & 0x00000020) != 0;
            self.m().has_avx_vnni = (cpu_info71[0] & 0x00000010) != 0;
            self.m().has_avx_vnni_int8 = (cpu_info71[3] & 0x00000010) != 0;
            self.m().has_fma3 = (cpu_info[2] & 0x00001000) != 0;
            self.m().has_f16c = (cpu_info[2] & 0x20000000) != 0;
            self.m().has_apx_f = (cpu_info71[3] & 0x00200000) != 0;
            if (cpu_info71[3] & 0x00080000) != 0 && num_ids >= 0x24 {
                let mut cpu_info24: [i32; 4] = [0; 4];
                __cpuid(cpu_info24.p().cast(), 0x24);
                self.m().has_avx10_1 = (cpu_info24[1] & 0xff) >= 1;
                rt::dcheck!(!self.has_avx10_1 || (cpu_info24[1] & 0x70000) == 0x70000);
            }
            // CET shadow stack feature flag. See
            // https://en.wikipedia.org/wiki/CPUID#EAX=7,_ECX=0:_Extended_Features
            self.m().has_cetss = (cpu_info70[2] & 0x00000080) != 0;
            // "Hypervisor Present Bit: Bit 31 of ECX of CPUID leaf 0x1."
            // See https://lwn.net/Articles/301888/
            // This is checking for any hypervisor. Hypervisors may choose not to
            // announce themselves. Hypervisors trap CPUID and sometimes return
            // different results to underlying hardware.
            self.m().is_running_in_vm = (cpu_info[2] & i32::MIN) != 0;
            if self.family == 6 {
                match self.model {
                    // SLT
                    // SLM
                    // AMT
                    28 | 38 | 54 | 39 | 53 | 55 | 74 | 77 | 76 | 110 => {
                        self.m().is_atom = true;
                    }
                    _ => {}
                }
                // CPUs that are affected by Intel JCC erratum:
                // https://www.intel.com/content/dam/support/us/en/documents/processors/mitigations-jump-conditional-code-erratum.pdf
                match self.model {
                    78 => {
                        self.m().has_intel_jcc_erratum = self.stepping == 3;
                    }
                    85 => {
                        self.m().has_intel_jcc_erratum = self.stepping == 4 || self.stepping == 7;
                    }
                    94 => {
                        self.m().has_intel_jcc_erratum = self.stepping == 3;
                    }
                    142 => {
                        self.m().has_intel_jcc_erratum =
                            self.stepping == 9 || self.stepping == 0xA || self.stepping == 0xB || self.stepping == 0xC;
                    }
                    158 => {
                        self.m().has_intel_jcc_erratum =
                            self.stepping == 9 || self.stepping == 0xA || self.stepping == 0xB || self.stepping == 0xD;
                    }
                    166 => {
                        self.m().has_intel_jcc_erratum = self.stepping == 0;
                    }
                    174 => {
                        self.m().has_intel_jcc_erratum = self.stepping == 0xA;
                    }
                    _ => {}
                }
            }
        }
        // There are separate feature flags for VEX-encoded GPR instructions.
        if num_ids >= 7 {
            __cpuid(cpu_info.p().cast(), 7);
            self.m().has_bmi1 = (cpu_info[1] & 8) != 0;
            self.m().has_bmi2 = (cpu_info[1] & 0x00000100) != 0;
        }
        // Query extended IDs.
        __cpuid(cpu_info.p().cast(), i32::MIN);
        let num_ext_ids = cpu_info[0] as u32;
        // Interpret extended CPU feature information.
        if num_ext_ids > 0x80000000 {
            __cpuid(cpu_info.p().cast(), -2147483647);
            self.m().has_lzcnt = (cpu_info[2] & 0x00000020) != 0;
            // SAHF must be probed in long mode.
            self.m().has_sahf = (cpu_info[2] & 1) != 0;
        }
        // Check if CPU has non stoppable time stamp counter.
        let parameter_containing_non_stop_time_stamp_counter: u32 = 0x80000007;
        if num_ext_ids >= parameter_containing_non_stop_time_stamp_counter {
            __cpuid(cpu_info.p().cast(), parameter_containing_non_stop_time_stamp_counter as i32);
            self.m().has_non_stop_time_stamp_counter = (cpu_info[3] & (1 << 8)) != 0;
        }
        let virtual_physical_address_bits: u32 = 0x80000008;
        if num_ext_ids >= virtual_physical_address_bits {
            __cpuid(cpu_info.p().cast(), virtual_physical_address_bits as i32);
            self.m().num_virtual_address_bits = (cpu_info[0] >> 8) & 0xff;
        }
        // This logic is replicated from cpu.cc present in chromium.src
        if !self.has_non_stop_time_stamp_counter && self.is_running_in_vm {
            let mut cpu_info_hv: [i32; 4] = [0; 4];
            __cpuid(cpu_info_hv.p().cast(), 0x40000000);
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
                self.m().has_non_stop_time_stamp_counter = true;
            }
        }
    }
}
