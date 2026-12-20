// Copyright 2021 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/tagging.h

// Enum configures Arm's MTE extension to operate in different modes
pub type TagViolationReportingMode = i32;
pub mod tag_violation_reporting_mode {
    pub const kUndefined: i32 = 0;
    pub const kDisabled: i32 = 1;
    pub const kSynchronous: i32 = 2;
    pub const kAsynchronous: i32 = 3;
}
