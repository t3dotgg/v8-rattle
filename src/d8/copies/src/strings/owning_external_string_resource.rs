// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/owning-external-string-resource.h

use crate::include::v8_primitive::String__ExternalOneByteStringResource;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::strings::owning_external_string_resource::{
    OwningExternalOneByteStringResource, OwningExternalOneByteStringResource_VTABLE,
};

impl OwningExternalOneByteStringResource {
    #[inline]
    pub unsafe fn new(source: basic_string_view<i8, char_traits_i8>) -> Self {
        let mut this = Self {
            base: String__ExternalOneByteStringResource::new(),
            length_: source.size(),
            storage_: rt::room!(unique_ptr_i8_array),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const OwningExternalOneByteStringResource_VTABLE.0.0.slots as *const rt::Table;
        this.storage_ = Self::CreateUninitializedStorage(this.length_);
        source.copy(this.storage_.get(), this.length_, 0);
        this
    }
}
