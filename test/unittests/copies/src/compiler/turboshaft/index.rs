// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/index.h

use std::marker::PhantomData;
use crate::lib::optional::optional_3;
use crate::src::compiler::turboshaft::index::{ConstOrV, OptionalOpIndex, OptionalV, V};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use rt::{Place as _, Ptr, Text as _};

impl OptionalV<Object> {
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_v_bigint(index: V<BigInt>) -> Self {
        Self { base: OptionalOpIndex::from_op_index(index.base), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_smi(index: V<Smi>) -> Self {
        Self { base: OptionalOpIndex::from_op_index(index.base), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_undefined(index: V<Undefined>) -> Self {
        Self { base: OptionalOpIndex::from_op_index(index.base), _of: PhantomData }
    }
}

impl ConstOrV<Smi, TaggedSmi, optional_3<TaggedSmi>> {
    #[inline]
    pub unsafe fn new(value: TaggedSmi) -> Self {
        Self { constant_value: optional_3::from_value_2(value), value: V::new(), _of: PhantomData }
    }
}
