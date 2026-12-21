// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/runtime-call-descriptors.h

use crate::src::base::small_vector::SmallVector;
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag, IndexTag0};
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::runtime_call_descriptors::{BigIntUnaryOpArguments, ReThrowArguments};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use rt::{Place as _, Ptr, Text as _};

impl BigIntUnaryOpArguments {
    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<BigInt>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
        self.collect_arguments_2(args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        &self,
        arg: V<Smi>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        args.push_back(arg.base);
    }
}

impl ReThrowArguments {
    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<Object>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
    }
}
