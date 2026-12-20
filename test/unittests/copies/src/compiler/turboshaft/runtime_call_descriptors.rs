// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/runtime-call-descriptors.h

use crate::src::base::logging::v8_fatal;
use crate::src::base::small_vector::SmallVector;
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag, IndexTag0};
use crate::src::compiler::turboshaft::index::{OpIndex, OptionalV, V};
use crate::src::compiler::turboshaft::runtime_call_descriptors::ThrowTypeErrorArguments;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;

impl ThrowTypeErrorArguments {
    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        SmallVector::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object(
        this: *const Self,
        arg: OptionalV<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        p4: IndexTag<1>,
    ) {
        rt::check!(
            !must_be_nullopt || !arg.base.has_value(),
            v8_fatal,
            c"After the first omitted optional argument, all remaining arguments must be omitted"
        );
        if arg.base.has_value() {
            SmallVector::push_back(args, arg.value().base);
            Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
        } else {
            Self::collect_arguments_3(this, args, true, IndexTag::<2> { _empty: 0 });
        }
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object_2(
        this: *const Self,
        arg: OptionalV<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        p4: IndexTag<2>,
    ) {
        rt::check!(
            !must_be_nullopt || !arg.base.has_value(),
            v8_fatal,
            c"After the first omitted optional argument, all remaining arguments must be omitted"
        );
        if arg.base.has_value() {
            SmallVector::push_back(args, arg.value().base);
            Self::collect_arguments_4(this, args, false, IndexTag::<3> { _empty: 0 });
        } else {
            Self::collect_arguments_4(this, args, true, IndexTag::<3> { _empty: 0 });
        }
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object_3(
        this: *const Self,
        arg: OptionalV<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        p4: IndexTag<3>,
    ) {
        rt::check!(
            !must_be_nullopt || !arg.base.has_value(),
            v8_fatal,
            c"After the first omitted optional argument, all remaining arguments must be omitted"
        );
        if arg.base.has_value() {
            SmallVector::push_back(args, arg.value().base);
        }
    }
}
