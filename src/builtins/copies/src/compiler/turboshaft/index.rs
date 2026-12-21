// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/index.h

use std::marker::PhantomData;
use crate::src::compiler::turboshaft::index::{V, V_TRAITS_REP};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::Union;
use rt::{Place as _, Ptr, Text as _};

impl V<BytecodeArray> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

pub static REP_STATIC: rt::Const<RegisterRepresentation> = rt::Const::new(V::<Smi>::REP);

impl V<Object> {
    /// V<T> is implicitly constructible from V<U> iff
    /// `v_traits<T>::implicitly_constructible_from<U>::value`. This is typically
    /// the case if T == U or T is a subclass of U. Different types may specify
    /// different conversion rules in the corresponding `v_traits` when necessary.
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_v_bytecode_array(index: V<BytecodeArray>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_feedback_vector_union(index: V<Union<FeedbackVector, Undefined>>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }
}
