// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/call-descriptors-util.h

use crate::src::base::small_vector::SmallVector;
use crate::src::compiler::turboshaft::builtin_call_descriptors::NonNumberToNumericArguments;
use crate::src::compiler::turboshaft::call_descriptors_util::{CallDescriptorBuilder, IndexTag0};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{BigIntUnaryOpArguments, ReThrowArguments};
use rt::{Place as _, Ptr, Text as _};

impl CallDescriptorBuilder {
    #[inline]
    pub unsafe fn arguments_to_vector_non_number_to_numeric_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<NonNumberToNumericArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_bigint_unary_op_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<BigIntUnaryOpArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_re_throw_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<ReThrowArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }
}
