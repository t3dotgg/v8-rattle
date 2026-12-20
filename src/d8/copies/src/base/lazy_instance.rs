// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::lib::__atomic::atomic::atomic_u8;
use crate::src::base::lazy_instance::LazyMutex;

impl LazyMutex {
    #[inline]
    pub unsafe fn new() -> Self { Self { once_: atomic_u8::new(), pad_1: [0; 7], storage_: [0; 8] } }
}
