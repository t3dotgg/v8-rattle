// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-value.h

use crate::include::v8_data::Data;
use crate::include::v8_internal::{Internals, Internals_StaticReadOnlyRoot, ValueHelper};
use crate::include::v8_local_handle::{Local_Data, Local_Value};

// *
// The superclass of all JavaScript values and objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub _empty: u8,
}

// *
// Can be used to avoid repeated expensive type checks for groups of objects
// that are expected to be similar (e.g. when Blink converts a bunch of
// JavaScript objects to "ScriptWrappable" after a "HasInstance" check) by
// making use of V8-internal "hidden classes". An object that has passed the
// full check can be remembered via {Update}; further objects can be queried
// using {Matches}.
// Note that the answer will be conservative/"best-effort": when {Matches}
// returns true, then the {candidate} can be relied upon to have the same
// shape/constructor/prototype/etc. as the {baseline}. Otherwise, no reliable
// statement can be made (the objects might still have indistinguishable shapes
// for all intents and purposes, but this mechanism, being optimized for speed,
// couldn't determine that quickly).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypecheckWitness {
    pub cached_map_: Local_Data,
}

impl Value {
    #[inline(always)]
    pub unsafe fn Cast_Data(value: *mut Data) -> *mut Self { value as *mut Self }

    #[inline(always)]
    pub unsafe fn IsUndefined(this: *const Self) -> bool { Self::QuickIsUndefined(this) }

    #[inline(always)]
    pub unsafe fn QuickIsUndefined(this: *const Self) -> bool {
        let obj = ValueHelper::ValueAsAddress_Value(this);
        Internals::is_identical(obj, Internals_StaticReadOnlyRoot::kUndefinedValue)
    }

    #[inline(always)]
    pub unsafe fn IsNull(this: *const Self) -> bool { Self::QuickIsNull(this) }

    #[inline(always)]
    pub unsafe fn QuickIsNull(this: *const Self) -> bool {
        let obj = ValueHelper::ValueAsAddress_Value(this);
        Internals::is_identical(obj, Internals_StaticReadOnlyRoot::kNullValue)
    }

    #[inline(always)]
    pub unsafe fn IsNullOrUndefined(this: *const Self) -> bool { Self::QuickIsNullOrUndefined(this) }

    #[inline(always)]
    pub unsafe fn QuickIsNullOrUndefined(this: *const Self) -> bool {
        Self::QuickIsNull(this) || Self::QuickIsUndefined(this)
    }

    #[inline(always)]
    pub unsafe fn IsTrue(this: *const Self) -> bool { Self::QuickIsTrue(this) }

    #[inline(always)]
    pub unsafe fn QuickIsTrue(this: *const Self) -> bool {
        let obj = ValueHelper::ValueAsAddress_Value(this);
        Internals::is_identical(obj, Internals_StaticReadOnlyRoot::kTrueValue)
    }

    #[inline(always)]
    pub unsafe fn IsFalse(this: *const Self) -> bool { Self::QuickIsFalse(this) }

    #[inline(always)]
    pub unsafe fn QuickIsFalse(this: *const Self) -> bool {
        let obj = ValueHelper::ValueAsAddress_Value(this);
        Internals::is_identical(obj, Internals_StaticReadOnlyRoot::kFalseValue)
    }

    #[inline(always)]
    pub unsafe fn IsString(this: *const Self) -> bool { Self::QuickIsString(this) }

    #[inline(always)]
    pub unsafe fn QuickIsString(this: *const Self) -> bool {
        let obj = ValueHelper::ValueAsAddress_Value(this);
        if !Internals::HasHeapObjectTag(obj) {
            return false;
        }
        Internals::CheckInstanceMapRange(
            obj,
            Internals_StaticReadOnlyRoot::kStringMapLowerBound,
            Internals_StaticReadOnlyRoot::kStringMapUpperBound,
        )
    }
}

impl TypecheckWitness {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn Matches(this: *const Self, candidate: Local_Value) -> bool {
        let obj = ValueHelper::ValueAsAddress_Value(Local_Value::op_deref(&raw const candidate));
        let obj_map = Internals::LoadMap(obj);
        let cached = ValueHelper::ValueAsAddress_Data(Local_Data::op_deref(&raw const (*this).cached_map_));
        obj_map == cached
    }
}
