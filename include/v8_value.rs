// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-value.h

use crate::include::v8_data::Data;
use crate::include::v8_internal::{Internals, StaticReadOnlyRoot, ValueHelper};
use crate::include::v8_local_handle::Local;

/// *
/// The superclass of all JavaScript values and objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub _empty: u8,
}

/// *
/// Can be used to avoid repeated expensive type checks for groups of objects
/// that are expected to be similar (e.g. when Blink converts a bunch of
/// JavaScript objects to "ScriptWrappable" after a "HasInstance" check) by
/// making use of V8-internal "hidden classes". An object that has passed the
/// full check can be remembered via {Update}; further objects can be queried
/// using {Matches}.
/// Note that the answer will be conservative/"best-effort": when {Matches}
/// returns true, then the {candidate} can be relied upon to have the same
/// shape/constructor/prototype/etc. as the {baseline}. Otherwise, no reliable
/// statement can be made (the objects might still have indistinguishable shapes
/// for all intents and purposes, but this mechanism, being optimized for speed,
/// couldn't determine that quickly).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypecheckWitness {
    pub cached_map: Local<Data>,
}

impl Value {
    #[inline(always)]
    pub unsafe fn cast(value: *mut Data) -> *mut Self { value as *mut Self }

    /// *
    /// Returns true if this value is the undefined value.  See ECMA-262
    /// 4.3.10.
    ///
    /// This is equivalent to `value === undefined` in JS.
    #[inline(always)]
    pub unsafe fn is_undefined(this: *const Self) -> bool { Self::quick_is_undefined(this) }

    #[inline(always)]
    pub unsafe fn quick_is_undefined(this: *const Self) -> bool {
        let obj = ValueHelper::value_as_address::<Self>(this);
        Internals::is_identical(obj, crate::static_roots::UndefinedValue)
    }

    /// *
    /// Returns true if this value is the null value.  See ECMA-262
    /// 4.3.11.
    ///
    /// This is equivalent to `value === null` in JS.
    #[inline(always)]
    pub unsafe fn is_null(this: *const Self) -> bool { Self::quick_is_null(this) }

    #[inline(always)]
    pub unsafe fn quick_is_null(this: *const Self) -> bool {
        let obj = ValueHelper::value_as_address::<Self>(this);
        Internals::is_identical(obj, crate::static_roots::NullValue)
    }

    /// *
    /// Returns true if this value is either the null or the undefined value.
    /// See ECMA-262
    /// 4.3.11. and 4.3.12
    ///
    /// This is equivalent to `value == null` in JS.
    #[inline(always)]
    pub unsafe fn is_null_or_undefined(this: *const Self) -> bool { Self::quick_is_null_or_undefined(this) }

    #[inline(always)]
    pub unsafe fn quick_is_null_or_undefined(this: *const Self) -> bool {
        Self::quick_is_null(this) || Self::quick_is_undefined(this)
    }

    /// *
    /// Returns true if this value is true.
    ///
    /// This is not the same as `boolean_value()`. The latter performs a
    /// conversion to boolean, i.e. the result of `Boolean(value)` in JS, whereas
    /// this checks `value === true`.
    #[inline(always)]
    pub unsafe fn is_true(this: *const Self) -> bool { Self::quick_is_true(this) }

    #[inline(always)]
    pub unsafe fn quick_is_true(this: *const Self) -> bool {
        let obj = ValueHelper::value_as_address::<Self>(this);
        Internals::is_identical(obj, crate::static_roots::TrueValue)
    }

    /// *
    /// Returns true if this value is false.
    ///
    /// This is not the same as `!boolean_value()`. The latter performs a
    /// conversion to boolean, i.e. the result of `!Boolean(value)` in JS, whereas
    /// this checks `value === false`.
    #[inline(always)]
    pub unsafe fn is_false(this: *const Self) -> bool { Self::quick_is_false(this) }

    #[inline(always)]
    pub unsafe fn quick_is_false(this: *const Self) -> bool {
        let obj = ValueHelper::value_as_address::<Self>(this);
        Internals::is_identical(obj, crate::static_roots::FalseValue)
    }

    /// *
    /// Returns true if this value is an instance of the String type.
    /// See ECMA-262 8.4.
    ///
    /// This is equivalent to `typeof value === 'string'` in JS.
    #[inline(always)]
    pub unsafe fn is_string(this: *const Self) -> bool { Self::quick_is_string(this) }

    #[inline(always)]
    pub unsafe fn quick_is_string(this: *const Self) -> bool {
        let obj = ValueHelper::value_as_address::<Self>(this);
        if !Internals::has_heap_object_tag(obj) {
            return false;
        }
        Internals::check_instance_map_range(
            obj,
            StaticReadOnlyRoot::STRING_MAP_LOWER_BOUND,
            crate::static_roots::ThinOneByteStringMap,
        )
    }
}

impl TypecheckWitness {
    /// *
    /// Checks whether {candidate} can cheaply be identified as being "similar"
    /// to the {baseline} that was passed to {Update} earlier.
    /// It's safe to call this on an uninitialized {TypecheckWitness} instance:
    /// it will then return {false} for any input.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn matches(this: *const Self, candidate: Local<Value>) -> bool {
        let obj = ValueHelper::value_as_address::<Value>(Local::<Value>::deref(&raw const candidate));
        let obj_map = Internals::load_map(obj);
        let cached = ValueHelper::value_as_address::<Data>(Local::<Data>::deref(&raw const (*this).cached_map));
        obj_map == cached
    }
}
