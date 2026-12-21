// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::NameBuffer;
use rt::{Place as _, Ptr, Text as _};

/// NameBuffer is an indirection that is needed to make sure that only a
/// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN: rt::Const<NameBuffer<53, 54>> =
    rt::Const::new(NameBuffer::<53, 54> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixin") });

pub static GET_TYPENAME_BUFFER_HOLDER: rt::Const<NameBuffer<46, 47>> =
    rt::Const::new(NameBuffer::<46, 47> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Holder") });
