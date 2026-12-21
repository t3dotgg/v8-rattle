// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashmap.h

use crate::src::base::hashmap::HashMap;
use rt::{Place as _, Ptr, Text as _};

/// Hashmap<void*, void*> which compares the key pointers directly.
impl rt::Destroy for HashMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashMap) { HashMap::destroy(&*this) }
}
