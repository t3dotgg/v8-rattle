// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/cpu-features.h

use crate::src::base::enum_set::EnumSet;
use crate::src::codegen::assembler::{CPU_FEATURES_INITIALIZED, CPU_FEATURES_SUPPORTED};
use crate::src::common::globals::BITS_PER_INT;

/// CPU feature flags.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CpuFeature {
    SSE4_2,
    SSE4_1,
    SSSE3,
    SSE3,
    SAHF,
    AVX,
    AVX2,
    AVX_VNNI,
    AVX_VNNI_INT8,
    FMA3,
    BMI1,
    BMI2,
    LZCNT,
    POPCNT,
    INTEL_ATOM,
    INTEL_JCC_ERRATUM_MITIGATION,
    CETSS,
    F16C,
    APX_F,
    AVX10_1,
    NUMBER_OF_CPU_FEATURES,
}

/// CpuFeatures keeps track of which features are supported by the target CPU.
/// Supported features must be enabled by a CpuFeatureScope before use.
/// Example:
///   if (assembler->is_supported(SSE3)) {
///     CpuFeatureScope fscope(assembler, SSE3);
///     // Generate code containing SSE3 instructions.
///   } else {
///     // Generate alternative code.
///   }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuFeatures {
    pub _empty: u8,
}

impl CpuFeatures {
    #[inline]
    pub unsafe fn probe(cross_compile: bool) {
        const { assert!(CpuFeature::NUMBER_OF_CPU_FEATURES as i32 <= BITS_PER_INT) };
        if *CPU_FEATURES_INITIALIZED.p() {
            return;
        }
        *CPU_FEATURES_INITIALIZED.p() = true;
        Self::probe_impl(cross_compile);
    }

    #[inline]
    pub unsafe fn supported_features() -> EnumSet<CpuFeature, u32> {
        Self::probe(false);
        *CPU_FEATURES_SUPPORTED.p()
    }

    #[inline]
    pub unsafe fn is_supported(f: CpuFeature) -> bool { (*CPU_FEATURES_SUPPORTED.p()).contains_cpu_feature(f) }

    #[inline]
    pub unsafe fn set_supported(f: CpuFeature) {
        EnumSet::<CpuFeature, u32>::add_cpu_feature(CPU_FEATURES_SUPPORTED.p(), f);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_supported_cpu_feature_set(f_set: EnumSet<CpuFeature, u32>) {
        EnumSet::<CpuFeature, u32>::add_cpu_feature_2(CPU_FEATURES_SUPPORTED.p(), f_set);
    }

    #[inline]
    pub unsafe fn set_unsupported(f: CpuFeature) {
        EnumSet::<CpuFeature, u32>::remove_cpu_feature(CPU_FEATURES_SUPPORTED.p(), f);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_unsupported_cpu_feature_set(f_set: EnumSet<CpuFeature, u32>) {
        EnumSet::<CpuFeature, u32>::remove_cpu_feature_set(CPU_FEATURES_SUPPORTED.p(), f_set);
    }
}
