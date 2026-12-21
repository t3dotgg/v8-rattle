// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/caged-heap-local-data.cc
// What libv8.so has in another form than src/heap/cppgc_internal/caged_heap_local_data.rs, or alone.

use super::*;

pub unsafe fn age_table_set_age_for_range_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    AgeTable::set_age_for_range(
        rt::this(Ptr::new(i0 as *mut AgeTable)),
        i1 as usize,
        i2 as usize,
        AgeTableAge::from_raw(i3 as u8),
        AdjacentCardsPolicy::from_raw(i4 as u8),
    );
    0
}

pub unsafe fn age_table_get_age_for_range_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = AgeTable::get_age_for_range(rt::this(Ptr::new(i0 as *mut AgeTable)), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<AgeTableAge, 1>(r);
    w_r[0]
}

pub unsafe fn age_table_reset_for_testing_for_cxx(i0: usize) -> usize {
    AgeTable::reset_for_testing(rt::this(Ptr::new(i0 as *mut AgeTable)));
    0
}
