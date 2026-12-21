// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/persistent-handles.h

use crate::src::handles::handles::Handle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedReadOnly};
use rt::{Place as _, Ptr, Text as _};

impl PersistentHandles {
    #[inline]
    pub unsafe fn new_handle_internalized_string(
        &self,
        obj: TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>,
    ) -> Handle<ReadOnly<InternalizedString>> {
        Handle::with_location(self.get_handle(obj.base.base.base.ptr()))
    }
}
