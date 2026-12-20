// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/external-entity-table.h

use crate::src::base::platform::mutex::MutexGuard;
use crate::src::sandbox::external_entity_table::{ExternalEntityTable_3b21_Space, ExternalEntityTable_787a_Space};

impl ExternalEntityTable_3b21_Space {
    // Similar to `num_segments()` but also locks the mutex.
    #[inline]
    pub unsafe fn NumSegmentsForTesting(this: *mut Self) -> u32 {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        Self::num_segments(this)
    }
}

impl ExternalEntityTable_787a_Space {
    #[inline]
    pub unsafe fn NumSegmentsForTesting(this: *mut Self) -> u32 {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        Self::num_segments(this)
    }
}
