// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/persistent-handles.h

use crate::src::handles::handles::Handle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{ReadOnly, Tagged_ReadOnly_InternalizedString};

impl PersistentHandles {
    #[inline]
    pub unsafe fn NewHandle_ReadOnly_InternalizedString(
        this: *mut Self,
        obj: Tagged_ReadOnly_InternalizedString,
    ) -> Handle<ReadOnly<InternalizedString>> {
        Handle::<ReadOnly<InternalizedString>>::new_usize_ptr(Self::GetHandle(this, obj.base.base.base.ptr()))
    }
}
