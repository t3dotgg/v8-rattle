// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/call-descriptors-util.h

use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ff5f3};
use crate::src::compiler::turboshaft::call_descriptors_util::{CallDescriptorBuilder, IndexTag_0};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::runtime_call_descriptors::runtime_ThrowTypeError_Arguments;

impl CallDescriptorBuilder {
    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_6c11e(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_ThrowTypeError_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_ThrowTypeError_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }
}
