// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/builtin-call-descriptors.h

use crate::src::base::small_vector::SmallVector;
use crate::src::compiler::turboshaft::builtin_call_descriptors::NonNumberToNumericArguments;
use crate::src::compiler::turboshaft::call_descriptors_util::IndexTag0;
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::objects::union::JSAnyNotNumber;

impl NonNumberToNumericArguments {
    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<JSAnyNotNumber>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}
