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

impl BigIntUnaryOpArguments {
    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<BigInt>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}

impl ReThrowArguments {
    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
    }
}
