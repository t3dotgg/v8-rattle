// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/maybe-handles.h

use crate::src::base::logging::V8_Fatal;
use crate::src::handles::handles::{DirectHandle_JSPromise, Handle_GlobalDictionary};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_JSPromise, MaybeHandle_GlobalDictionary};

impl MaybeHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }

    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_GlobalDictionary {
        self.Check();
        Handle_GlobalDictionary::new_usize_ptr(self.base.location_)
    }
}

impl MaybeDirectHandle_JSPromise {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_JSPromise {
        DirectHandle_JSPromise::new_JSPromise(self.handle_.ToHandleChecked())
    }
}
