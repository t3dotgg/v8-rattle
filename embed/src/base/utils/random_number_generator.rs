// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/utils/random-number-generator.cc, src/base/utils/random-number-generator.h
// What libv8.so has in another form than src/base/utils/random_number_generator.rs, or alone.

use super::*;

pub static ENTROPY_SOURCE: rt::Global<Option<unsafe extern "C" fn(*mut u8, usize) -> bool>> = rt::Global::new(None);

impl RandomNumberGenerator {
    pub unsafe fn set_entropy_source(source: Option<unsafe extern "C" fn(*mut u8, usize) -> bool>) {
        let _lock_guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(ENTROPY_MUTEX.p())));
        *ENTROPY_SOURCE.p() = source;
    }
}
