// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles.h

use std::marker::PhantomData;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use rt::{Place as _, Ptr, Text as _};

impl DirectHandle<Object, Handle<Object>> {
    #[inline(always)]
    pub unsafe fn from_handle_map(handle: Handle_2<Map>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}
