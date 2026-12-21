// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/check.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

macro_rules! sbxcheck {
    ($condition:expr, $text:literal) => {
        rt::check!($condition, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use sbxcheck;

macro_rules! sbxcheck_eq {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = $lhs == $rhs;
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($lhs:expr, $text:literal) => {
        let _cmp = matches!($lhs, crate::src::objects::code_kind::CodeKind::BASELINE);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($lhs:expr) => {
        let _cmp = matches!($lhs, crate::src::wasm::stacks::StackState::Active);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, c"from->jmpbuf()->state == wasm::JumpBuffer::Active");
    };
}
pub(crate) use sbxcheck_eq;

macro_rules! sbxcheck_ge {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = $lhs >= $rhs;
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($lhs:expr, $rhs:expr) => {
        let _cmp = crate::src::copies::base::logging::cmp_ge_impl_u32($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, c"length >= 2");
    };
}
pub(crate) use sbxcheck_ge;

macro_rules! sbxcheck_lt {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = $lhs < $rhs;
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use sbxcheck_lt;

macro_rules! sbxcheck_le {
    ($lhs:expr) => {
        let _cmp =
            crate::src::base::logging::cmp_le_impl_lhs_i32($lhs, crate::src::maglev::maglev_ir::NodeBase::MAX_INPUTS);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, c"input_count <= kMaxInputs");
    };
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = $lhs <= $rhs;
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use sbxcheck_le;

macro_rules! sbxcheck_bounds {
    ($index:expr, $limit:expr, $text:literal) => {
        let _cmp = $index < $limit;
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use sbxcheck_bounds;
