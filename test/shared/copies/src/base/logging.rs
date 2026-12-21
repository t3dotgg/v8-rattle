// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::lib::string::{eq, eq_str, string};
use crate::lib::string_view::string_view;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::union::Union;
use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn cmp_eq_impl_str(lhs: Ptr<i8>, rhs: Ptr<string>) -> bool { eq_str(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_string_2(lhs: Ptr<string>, rhs: Ptr<string>) -> bool { eq(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_string_view(lhs: string_view, rhs: Ptr<i8>) -> bool {
    crate::lib::string_view::eq(lhs, string_view::from_value(rhs))
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_smi_object(lhs: TaggedSmi, rhs: TaggedObject) -> bool { lhs.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_smi_smi(lhs: TaggedSmi, rhs: TaggedSmi) -> bool { lhs.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_string(lhs: Tagged<String>, rhs: TaggedUnion<Union<String, Undefined>>) -> bool {
    lhs.base.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl(lhs: Tagged<FixedArray>, rhs: Tagged<FixedArray>) -> bool { lhs.base.base.ne(rhs.base.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i8(lhs: i8, rhs: u16) -> bool { lhs >= 0 && lhs as u8 as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32(lhs: i32, rhs: u8) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }
