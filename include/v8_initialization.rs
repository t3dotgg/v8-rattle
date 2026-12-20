// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-initialization.h

/// *
/// Container class for static utility functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8 {
    pub _empty: u8,
}

impl V8 {
    /// *
    /// Initializes V8. This function needs to be called before the first Isolate
    /// is created. It always returns true.
    #[inline(always)]
    pub unsafe fn Initialize() -> bool {
        let kBuildConfiguration: i32 = 7;
        Self::Initialize_i32(kBuildConfiguration)
    }
}

/// *
/// The mode the V8 sandbox operates in.
///
/// These values are persisted to logs. Entries should not be renumbered and
/// numeric values should never be reused. If you add new items here, update
/// V8SandboxMode in tools/metrics/histograms/metadata/v8/enums.xml in
/// Chromium.
pub type V8_SandboxMode = u8;
pub mod v8_sandbox_mode {
    /// *
    /// The sandbox is configured securely with a full reservation and an
    /// inaccessible Smi address range.
    pub const kSecure: u8 = 0;
    /// *
    /// The sandbox is configured insecurely without a known reason.
    pub const kInsecure: u8 = 1;
    /// *
    /// The sandbox is partially reserved, but the Smi address range is
    /// inaccessible.
    pub const kInsecurePartialReservationSmiInaccessible: u8 = 2;
    /// *
    /// The sandbox is fully reserved, but the Smi address range is accessible.
    pub const kInsecureFullReservationSmiAccessible: u8 = 3;
    /// *
    /// The sandbox is partially reserved and the Smi address range is
    /// accessible.
    pub const kInsecurePartialReservationSmiAccessible: u8 = 4;
    pub const kMaxValue: u8 = kInsecurePartialReservationSmiAccessible;
}

pub type V8_WasmMemoryType = i32;
pub mod v8_wasm_memory_type {
    pub const kMemory32: i32 = 0;
    pub const kMemory64: i32 = 1;
}

pub type V8_BuildConfigurationFeatures = u32;
impl V8 {
    pub const kPointerCompression: V8_BuildConfigurationFeatures = 1 << 0;
    pub const k31BitSmis: V8_BuildConfigurationFeatures = 1 << 1;
    pub const kSandbox: V8_BuildConfigurationFeatures = 1 << 2;
    pub const kTargetOsIsAndroid: V8_BuildConfigurationFeatures = 1 << 3;
    pub const kEnableChecks: V8_BuildConfigurationFeatures = 1 << 4;
}
