// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-initialization.h

use crate::include::v8_snapshot::StartupData;
use rt::{Place as _, Ptr, Text as _};

/// Container class for static utility functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8 {
    pub _empty: u8,
}

/// The mode the V8 sandbox operates in.
///
/// These values are persisted to logs. Entries should not be renumbered and
/// numeric values should never be reused. If you add new items here, update
/// V8SandboxMode in tools/metrics/histograms/metadata/v8/enums.xml in
/// Chromium.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SandboxMode {
    /// The sandbox is configured securely with a full reservation and an
    /// inaccessible Smi address range.
    Secure = 0,
    /// The sandbox is configured insecurely without a known reason.
    Insecure = 1,
    /// The sandbox is partially reserved, but the Smi address range is
    /// inaccessible.
    InsecurePartialReservationSmiInaccessible = 2,
    /// The sandbox is fully reserved, but the Smi address range is accessible.
    InsecureFullReservationSmiAccessible = 3,
    /// The sandbox is partially reserved and the Smi address range is
    /// accessible.
    InsecurePartialReservationSmiAccessible = 4,
}

impl SandboxMode {
    pub const MAX_VALUE: Self = Self::InsecurePartialReservationSmiAccessible;
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmMemoryType {
    Memory32,
    Memory64,
}

pub type BuildConfigurationFeatures = u32;
impl V8 {
    pub const POINTER_COMPRESSION: BuildConfigurationFeatures = 1 << 0;
    pub const _31_BIT_SMIS: BuildConfigurationFeatures = 1 << 1;
    pub const SANDBOX: BuildConfigurationFeatures = 1 << 2;
    pub const TARGET_OS_IS_ANDROID: BuildConfigurationFeatures = 1 << 3;
    pub const ENABLE_CHECKS: BuildConfigurationFeatures = 1 << 4;

    pub unsafe fn set_snapshot_data_blob_plain(p0: *mut StartupData) { Self::set_snapshot_data_blob(Ptr::new(p0)) }

    /// Initializes V8. This function needs to be called before the first Isolate
    /// is created. It always returns true.
    #[inline(always)]
    pub unsafe fn initialize() -> bool {
        let build_configuration: i32 = 7;
        Self::initialize_with_build_config(build_configuration)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_initialization.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
