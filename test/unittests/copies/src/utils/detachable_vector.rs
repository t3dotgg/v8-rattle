// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/detachable-vector.h

use crate::src::utils::detachable_vector::{DetachableVector, DetachableVectorBase_kMinimumCapacity};

impl DetachableVector<usize> {
    #[inline]
    pub unsafe fn internal_shrink_to_fit_08752(this: *mut Self) {
        let new_capacity = (*this).base.size_.max(*DetachableVectorBase_kMinimumCapacity.p());
        if new_capacity < (*this).base.capacity_ / 2 {
            Self::internal_Resize_usize_1e881(this, new_capacity);
        }
    }
}
