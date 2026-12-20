// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles.h

use std::marker::PhantomData;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;

impl DirectHandle<Object> {
    #[inline(always)]
    pub unsafe fn from_handle_map(handle: Handle<Map>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}
