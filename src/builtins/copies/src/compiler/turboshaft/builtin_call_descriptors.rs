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
use rt::{Place as _, Ptr, Text as _};

impl NonNumberToNumericArguments {
    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<JSAnyNotNumber>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
    }
}
