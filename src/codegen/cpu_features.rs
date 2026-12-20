// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/cpu-features.h

use crate::src::base::enum_set::EnumSet;
use crate::src::codegen::assembler::{CpuFeatures_initialized_, CpuFeatures_supported_};
use crate::src::common::globals::kBitsPerInt;

/// CPU feature flags.
pub type CpuFeature = u32;
pub const SSE4_2: CpuFeature = 0;
pub const SSE4_1: CpuFeature = 1;
pub const SSSE3: CpuFeature = 2;
pub const SSE3: CpuFeature = 3;
pub const SAHF: CpuFeature = 4;
pub const AVX: CpuFeature = 5;
pub const AVX2: CpuFeature = 6;
pub const AVX_VNNI: CpuFeature = 7;
pub const AVX_VNNI_INT8: CpuFeature = 8;
pub const FMA3: CpuFeature = 9;
pub const BMI1: CpuFeature = 10;
pub const BMI2: CpuFeature = 11;
pub const LZCNT: CpuFeature = 12;
pub const POPCNT: CpuFeature = 13;
pub const INTEL_ATOM: CpuFeature = 14;
pub const INTEL_JCC_ERRATUM_MITIGATION: CpuFeature = 15;
pub const CETSS: CpuFeature = 16;
pub const F16C: CpuFeature = 17;
pub const APX_F: CpuFeature = 18;
pub const AVX10_1: CpuFeature = 19;
pub const NUMBER_OF_CPU_FEATURES: CpuFeature = 20;

/// CpuFeatures keeps track of which features are supported by the target CPU.
/// Supported features must be enabled by a CpuFeatureScope before use.
/// Example:
///   if (assembler->IsSupported(SSE3)) {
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
    pub unsafe fn Probe(cross_compile: bool) {
        const { assert!(NUMBER_OF_CPU_FEATURES as i32 <= kBitsPerInt) };
        if *CpuFeatures_initialized_.p() {
            return;
        }
        *CpuFeatures_initialized_.p() = true;
        Self::ProbeImpl(cross_compile);
    }

    #[inline]
    pub unsafe fn SupportedFeatures() -> EnumSet<u32> {
        Self::Probe(false);
        *CpuFeatures_supported_.p()
    }

    #[inline]
    pub unsafe fn IsSupported(f: CpuFeature) -> bool { (*CpuFeatures_supported_.p()).contains_CpuFeature(f) }

    #[inline]
    pub unsafe fn SetSupported(f: CpuFeature) { <EnumSet<u32>>::Add_CpuFeature(CpuFeatures_supported_.p(), f); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn SetSupported_CpuFeatureSet(f_set: EnumSet<u32>) {
        <EnumSet<u32>>::Add_CpuFeatureSet(CpuFeatures_supported_.p(), f_set);
    }

    #[inline]
    pub unsafe fn SetUnsupported(f: CpuFeature) { <EnumSet<u32>>::Remove_CpuFeature(CpuFeatures_supported_.p(), f); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn SetUnsupported_CpuFeatureSet(f_set: EnumSet<u32>) {
        <EnumSet<u32>>::Remove_CpuFeatureSet(CpuFeatures_supported_.p(), f_set);
    }
}
