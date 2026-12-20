// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-value.h

use crate::include::v8_data::Data;
use crate::include::v8_internal::{Internals, Internals_StaticReadOnlyRoot, ValueHelper};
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
    pub cached_map_: Local<Data>,
}

impl Value {
    #[inline(always)]
    pub unsafe fn Cast_Data(value: *mut Data) -> *mut Self { value as *mut Self }

    /// *
    /// Returns true if this value is the undefined value.  See ECMA-262
    /// 4.3.10.
    ///
    /// This is equivalent to `value === undefined` in JS.
    #[inline(always)]
    pub unsafe fn IsUndefined(this: *const Self) -> bool { Self::QuickIsUndefined(this) }

    #[inline(always)]
    pub unsafe fn QuickIsUndefined(this: *const Self) -> bool {
        let obj = ValueHelper::ValueAsAddress::<Self>(this);
        Internals::is_identical(obj, crate::static_roots::UndefinedValue)
    }

    /// *
    /// Returns true if this value is the null value.  See ECMA-262
    /// 4.3.11.
    ///
    /// This is equivalent to `value === null` in JS.
    #[inline(always)]
    pub unsafe fn IsNull(this: *const Self) -> bool { Self::QuickIsNull(this) }

    #[inline(always)]
    pub unsafe fn QuickIsNull(this: *const Self) -> bool {
        let obj = ValueHelper::ValueAsAddress::<Self>(this);
        Internals::is_identical(obj, crate::static_roots::NullValue)
    }

    /// *
    /// Returns true if this value is either the null or the undefined value.
    /// See ECMA-262
    /// 4.3.11. and 4.3.12
    ///
    /// This is equivalent to `value == null` in JS.
    #[inline(always)]
    pub unsafe fn IsNullOrUndefined(this: *const Self) -> bool { Self::QuickIsNullOrUndefined(this) }

    #[inline(always)]
    pub unsafe fn QuickIsNullOrUndefined(this: *const Self) -> bool {
        Self::QuickIsNull(this) || Self::QuickIsUndefined(this)
    }

    /// *
    /// Returns true if this value is true.
    ///
    /// This is not the same as `BooleanValue()`. The latter performs a
    /// conversion to boolean, i.e. the result of `Boolean(value)` in JS, whereas
    /// this checks `value === true`.
    #[inline(always)]
    pub unsafe fn IsTrue(this: *const Self) -> bool { Self::QuickIsTrue(this) }

    #[inline(always)]
    pub unsafe fn QuickIsTrue(this: *const Self) -> bool {
        let obj = ValueHelper::ValueAsAddress::<Self>(this);
        Internals::is_identical(obj, crate::static_roots::TrueValue)
    }

    /// *
    /// Returns true if this value is false.
    ///
    /// This is not the same as `!BooleanValue()`. The latter performs a
    /// conversion to boolean, i.e. the result of `!Boolean(value)` in JS, whereas
    /// this checks `value === false`.
    #[inline(always)]
    pub unsafe fn IsFalse(this: *const Self) -> bool { Self::QuickIsFalse(this) }

    #[inline(always)]
    pub unsafe fn QuickIsFalse(this: *const Self) -> bool {
        let obj = ValueHelper::ValueAsAddress::<Self>(this);
        Internals::is_identical(obj, crate::static_roots::FalseValue)
    }

    /// *
    /// Returns true if this value is an instance of the String type.
    /// See ECMA-262 8.4.
    ///
    /// This is equivalent to `typeof value === 'string'` in JS.
    #[inline(always)]
    pub unsafe fn IsString(this: *const Self) -> bool { Self::QuickIsString(this) }

    #[inline(always)]
    pub unsafe fn QuickIsString(this: *const Self) -> bool {
        let obj = ValueHelper::ValueAsAddress::<Self>(this);
        if !Internals::HasHeapObjectTag(obj) {
            return false;
        }
        Internals::CheckInstanceMapRange(
            obj,
            Internals_StaticReadOnlyRoot::kStringMapLowerBound,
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
    pub unsafe fn Matches(this: *const Self, candidate: Local<Value>) -> bool {
        let obj = ValueHelper::ValueAsAddress::<Value>(Local::<Value>::op_deref(&raw const candidate));
        let obj_map = Internals::LoadMap(obj);
        let cached = ValueHelper::ValueAsAddress::<Data>(Local::<Data>::op_deref(&raw const (*this).cached_map_));
        obj_map == cached
    }
}
