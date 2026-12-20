// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/owning-external-string-resource.h

use crate::include::v8_primitive::ExternalOneByteStringResource;
use crate::lib::memory::UniquePtrI8Array;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::strings::owning_external_string_resource::{
    OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE, OwningExternalStringResourceImplI8,
};

impl OwningExternalStringResourceImplI8 {
    #[inline]
    pub unsafe fn new(source: basic_string_view<i8, CharTraitsI8>) -> Self {
        let mut this = Self {
            base: ExternalOneByteStringResource::new(),
            length: source.size(),
            storage: rt::room!(UniquePtrI8Array),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE.0.0.slots as *const rt::Table;
        this.storage = Self::create_uninitialized_storage(this.length);
        source.copy(this.storage.get(), this.length, 0);
        this
    }
}
