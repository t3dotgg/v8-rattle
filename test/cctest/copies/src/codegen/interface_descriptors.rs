// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/interface-descriptors-inl.h

use crate::src::codegen::interface_descriptors::StaticCallInterfaceDescriptor;
use crate::src::gen_::intl_wasm::interface_descriptors::{
    FlattenIntoArrayWithMapFnDescriptor, FlattenIntoArrayWithMapFnDescriptorParameterIndices,
};
use rt::{Place as _, Ptr, Text as _};

impl StaticCallInterfaceDescriptor<FlattenIntoArrayWithMapFnDescriptor> {
    #[inline]
    pub unsafe fn get_parameter_count() -> i32 {
        FlattenIntoArrayWithMapFnDescriptorParameterIndices::ParameterCount as i32
    }
}
