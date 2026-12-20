// Copyright 2021 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/tagging.h

// This file contains method definitions to support Armv8.5-A's memory tagging
// extension.

/// Enum configures Arm's MTE extension to operate in different modes
pub type TagViolationReportingMode = i32;
pub mod tag_violation_reporting_mode {
    /// Default settings
    pub const kUndefined: i32 = 0;
    /// MTE explicitly disabled.
    pub const kDisabled: i32 = 1;
    /// Precise tag violation reports, higher overhead. Good for unittests
    /// and security critical threads.
    pub const kSynchronous: i32 = 2;
    /// Imprecise tag violation reports (async mode). Lower overhead.
    pub const kAsynchronous: i32 = 3;
}
