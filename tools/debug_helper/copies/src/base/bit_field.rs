// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::src::base::bit_field::{BIT_FIELD_SIZE_1, BIT_FIELD_SIZE_16, BIT_FIELD_SIZE_4};
use rt::{Place as _, Ptr, Text as _};

pub static SIZE_BOOL_STATIC: rt::Const<i32> = rt::Const::new(BIT_FIELD_SIZE_1);

pub static SIZE_U32_STATIC: rt::Const<i32> = rt::Const::new(BIT_FIELD_SIZE_16);

pub static SIZE_INITIALIZATION_FLAG_STATIC: rt::Const<i32> = rt::Const::new(BIT_FIELD_SIZE_1);

pub static SIZE_IS_STATIC_FLAG_STATIC: rt::Const<i32> = rt::Const::new(BIT_FIELD_SIZE_1);

pub static SIZE_MAYBE_ASSIGNED_FLAG_STATIC: rt::Const<i32> = rt::Const::new(BIT_FIELD_SIZE_1);

pub static SIZE_VARIABLE_MODE_STATIC: rt::Const<i32> = rt::Const::new(BIT_FIELD_SIZE_4);
