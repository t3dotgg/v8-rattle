// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/owning-external-string-resource.h

use std::marker::PhantomData;
use crate::include::v8_primitive::ExternalOneByteStringResource;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::string_view::string_view;
use crate::src::strings::owning_external_string_resource::{
    OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE, OwningExternalOneByteStringResource,
};
use rt::{Place as _, Ptr, Text as _};

impl OwningExternalOneByteStringResource {
    #[inline]
    pub unsafe fn new(source: string_view) -> Self {
        let mut this = Self {
            base: ExternalOneByteStringResource::new(),
            length: source.size(),
            storage: rt::room!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE));
        this.storage = Self::create_uninitialized_storage(this.length);
        source.copy(this.storage.get(), this.length, 0);
        this
    }
}
