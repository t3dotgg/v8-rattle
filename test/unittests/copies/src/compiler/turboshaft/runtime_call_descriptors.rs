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
use rt::{Place as _, Ptr, Text as _};

impl ThrowTypeErrorArguments {
    #[inline]
    pub unsafe fn collect_arguments_impl(
        &self,
        arg: V<Smi>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        p3: bool,
        p4: IndexTag0,
    ) {
        args.push_back(arg.base);
        self.collect_arguments_2(args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object(
        &self,
        arg: OptionalV<Object>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        must_be_nullopt: bool,
        p4: IndexTag<1>,
    ) {
        rt::check!(
            !must_be_nullopt || !arg.has_value(),
            v8_fatal,
            c"After the first omitted optional argument, all remaining arguments must be omitted"
        );
        if arg.has_value() {
            args.push_back(arg.value().base);
            self.collect_arguments_3(args, false, IndexTag::<2> { _empty: 0 });
        } else {
            self.collect_arguments_3(args, true, IndexTag::<2> { _empty: 0 });
        }
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object_2(
        &self,
        arg: OptionalV<Object>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        must_be_nullopt: bool,
        p4: IndexTag<2>,
    ) {
        rt::check!(
            !must_be_nullopt || !arg.has_value(),
            v8_fatal,
            c"After the first omitted optional argument, all remaining arguments must be omitted"
        );
        if arg.has_value() {
            args.push_back(arg.value().base);
            self.collect_arguments_4(args, false, IndexTag::<3> { _empty: 0 });
        } else {
            self.collect_arguments_4(args, true, IndexTag::<3> { _empty: 0 });
        }
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object_3(
        &self,
        arg: OptionalV<Object>,
        args: Ptr<SmallVector<OpIndex, 8>>,
        must_be_nullopt: bool,
        p4: IndexTag<3>,
    ) {
        rt::check!(
            !must_be_nullopt || !arg.has_value(),
            v8_fatal,
            c"After the first omitted optional argument, all remaining arguments must be omitted"
        );
        if arg.has_value() {
            args.push_back(arg.value().base);
        }
    }
}
