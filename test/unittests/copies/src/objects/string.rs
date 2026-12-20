// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_ConsString, DirectHandle_String_, Handle_ConsString, Handle_String_};
use crate::src::objects::casting::{Cast_ConsString_String__Tagged, Cast_ThinString_String__Tagged};
use crate::src::objects::string::{ConsString, StringShape, String_, ThinString};
use crate::src::objects::tagged::Tagged_String_;
use crate::test_::unittests::copies::src::objects::casting::{Cast_ConsString_ConsString_Handle, Cast_ConsString_bc43};

impl String_ {
    // Note that RegExpExecInternal currently relies on this to in-place flatten
    // the input `string`.
    // static
    #[inline(always)]
    pub unsafe fn Flatten_ConsString_DirectHandle(
        isolate: *mut Isolate,
        string: DirectHandle_ConsString,
        allocation: AllocationType,
    ) -> DirectHandle_String_ {
        let mut s = Tagged_String_::new_ConsString(string.op_deref());
        let mut shape = StringShape::new_Tagged_String_(s);
        // Shortcut already-flat strings.
        if shape.IsDirect() {
            return DirectHandle_String_::new_ConsString(string);
        }
        if shape.IsCons() {
            let cons = Cast_ConsString_String__Tagged(s, SourceLocation::CurrentIfDebug());
            if !ConsString::IsFlat(cons.op_arrow()) {
                let result = Self::SlowFlatten_DirectHandle(
                    isolate,
                    Cast_ConsString_bc43(string, SourceLocation::CurrentIfDebug()),
                    allocation,
                );
                return result;
            }
            s = ConsString::first(cons.op_arrow());
            shape = StringShape::new_Tagged_String_(s);
        }
        if shape.IsThin() {
            Tagged_String_::op_assign_InternalizedString(
                &raw mut s,
                ThinString::actual(Cast_ThinString_String__Tagged(s, SourceLocation::CurrentIfDebug()).op_arrow()),
            );
        }
        DirectHandle_String_::new_Tagged_String__Isolate_ptr(s, isolate)
    }

    #[inline(always)]
    pub unsafe fn Flatten_ConsString_Handle(
        isolate: *mut Isolate,
        string: Handle_ConsString,
        allocation: AllocationType,
    ) -> Handle_String_ {
        let mut s = Tagged_String_::new_ConsString(string.op_deref());
        let mut shape = StringShape::new_Tagged_String_(s);
        // Shortcut already-flat strings.
        if shape.IsDirect() {
            return Handle_String_::new_ConsString(string);
        }
        if shape.IsCons() {
            let cons = Cast_ConsString_String__Tagged(s, SourceLocation::CurrentIfDebug());
            if !ConsString::IsFlat(cons.op_arrow()) {
                let result = Self::SlowFlatten_Handle(
                    isolate,
                    Cast_ConsString_ConsString_Handle(string, SourceLocation::CurrentIfDebug()),
                    allocation,
                );
                return result;
            }
            s = ConsString::first(cons.op_arrow());
            shape = StringShape::new_Tagged_String_(s);
        }
        if shape.IsThin() {
            Tagged_String_::op_assign_InternalizedString(
                &raw mut s,
                ThinString::actual(Cast_ThinString_String__Tagged(s, SourceLocation::CurrentIfDebug()).op_arrow()),
            );
        }
        Handle_String_::new_Tagged_String__Isolate_ptr(s, isolate)
    }
}
