// Copyright 2022 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/thread_isolation/pkey.h

use rt::{Place as _, Ptr, Text as _};

pub const INVALID_PKEY: i32 = -1;

pub static INVALID_PKEY_STATIC: rt::Const<i32> = rt::Const::new(INVALID_PKEY);
