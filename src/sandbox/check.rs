// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/check.h

macro_rules! sbxcheck {
    ($condition:expr, $text:literal) => {
        rt::check!($condition, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use sbxcheck;

macro_rules! sbxcheck_eq {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_tagged::<
            crate::src::objects::bytecode_array::BytecodeArray,
            crate::src::objects::bytecode_array::BytecodeArray,
        >($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use sbxcheck_eq;

#[cfg(not(feature = "libv8.so"))]
macro_rules! sbxcheck_ge {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_ge_impl_i32($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($lhs:expr, $rhs:expr) => {
        let _cmp = crate::src::copies::base::logging::cmp_ge_impl_u32_2($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, c"length >= 2");
    };
}
#[cfg(not(feature = "libv8.so"))]
pub(crate) use sbxcheck_ge;

macro_rules! sbxcheck_le {
    ($lhs:expr) => {
        let _cmp = crate::src::base::logging::cmp_le_impl_i32_lhs::<usize>(
            $lhs,
            crate::src::maglev::maglev_ir::NodeBase::MAX_INPUTS,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, c"input_count <= kMaxInputs");
    };
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_le_impl_u32_u32($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($lhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_le_impl_u32_u32(
            $lhs,
            crate::src::objects::string::String::MAX_LENGTH,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use sbxcheck_le;

macro_rules! sbxcheck_bounds {
    ($index:expr, $limit:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_lt_impl_lhs_u32_u32($index, $limit);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use sbxcheck_bounds;

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/sandbox/check.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
