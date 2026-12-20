// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/globals.h

pub const kKB: usize = 1024;

pub const kMB: usize = kKB * 1024;

/// AccessMode used for choosing between atomic and non-atomic accesses.
pub type AccessMode = u8;
pub mod access_mode {
    pub const kNonAtomic: u8 = 0;
    pub const kAtomic: u8 = 1;
}

// See 6.7.6 (http://eel.is/c++draft/basic.align) for alignment restrictions. We
// do not fully support all alignment restrictions (following
// alignof(std​::​max_­align_­t)) but limit to alignof(double).
//
// This means that any scalar type with stricter alignment requirements (in
// practice: long double) cannot be used unrestricted in garbage-collected
// objects.

pub const kAllocationGranularity: usize = 8;

pub const kAllocationMask: usize = kAllocationGranularity - 1;

pub const kPageSizeLog2: usize = 17;

pub static kPageSizeLog2_: rt::Const<usize> = rt::Const::new(kPageSizeLog2);

pub const kPageSize: usize = (1i32 << kPageSizeLog2) as usize;

pub static kPageSize_: rt::Const<usize> = rt::Const::new(kPageSize);

pub const kPageOffsetMask: usize = kPageSize - 1;

pub const kPageBaseMask: usize = !kPageOffsetMask;

pub const kLargeObjectSizeThreshold: usize = kPageSize / 2;

pub const kFreeListGCInfoIndex: u16 = 0;

pub const kFreeListEntrySize: usize = 2 * size_of::<usize>();
