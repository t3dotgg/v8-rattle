// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93,
};
use crate::src::objects::string::{ConsString, InternalizedString, StringShape, String_, ThinString};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};

impl String_ {
    // Flattens the string.  Checks first inline to see if it is
    // necessary. The given `string` is in-place flattened, i.e. both
    //
    //   `t = String::Flatten(s); s->IsFlat()` and
    //   `t = String::Flatten(s); t->IsFlat()`
    //
    // hold. `t` may be an unwrapped but semantically equivalent component of `s`.
    //
    // Non-flat ConsStrings are physically flattened by allocating a sequential
    // string with the same data as the given string. The input `string` is
    // mutated to a degenerate form, where the first component is the new
    // sequential string and the second component is the empty string.  This form
    // is considered flat, i.e. the string is in-place flattened.
    //
    // Degenerate cons strings are handled specially by the garbage
    // collector (see IsShortcutCandidate).

    /// Note that RegExpExecInternal currently relies on this to in-place flatten
    /// the input `string`.
    /// static
    #[inline(always)]
    pub unsafe fn Flatten_ConsString_DirectHandle(
        isolate: *mut Isolate,
        string: DirectHandle<ConsString>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let mut s = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_2b277::<ConsString>(
            string.internal_op_deref_const_6bcd5(),
        );
        let mut shape = StringShape::new_Tagged_String_(s);
        // Shortcut already-flat strings.
        if shape.IsDirect() {
            return DirectHandle::<Self>::new_T_669::<ConsString>(string);
        }
        if shape.IsCons() {
            let cons =
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, ConsString>(s, SourceLocation::CurrentIfDebug());
            if !ConsString::IsFlat(cons.op_arrow()) {
                let result = Self::SlowFlatten_DirectHandle(
                    isolate,
                    internal_Cast_T_SourceLocation_520_cef79::<ConsString, ConsString>(
                        string,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    allocation,
                );
                return result;
            }
            s = ConsString::first(cons.op_arrow());
            shape = StringShape::new_Tagged_String_(s);
        }
        if shape.IsThin() {
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
                &raw mut s,
                ThinString::actual(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Self, ThinString>(s, SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                ),
            );
        }
        DirectHandle::<Self>::internal_new_T_Isolate_ptr_439a9(s, isolate)
    }

    #[inline(always)]
    pub unsafe fn Flatten_ConsString_Handle(
        isolate: *mut Isolate,
        string: Handle<ConsString>,
        allocation: AllocationType,
    ) -> Handle<Self> {
        let mut s = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_2b277::<ConsString>(
            string.internal_op_deref_const_a21ff(),
        );
        let mut shape = StringShape::new_Tagged_String_(s);
        // Shortcut already-flat strings.
        if shape.IsDirect() {
            return Handle::<Self>::new_T_172::<ConsString>(string);
        }
        if shape.IsCons() {
            let cons =
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, ConsString>(s, SourceLocation::CurrentIfDebug());
            if !ConsString::IsFlat(cons.op_arrow()) {
                let result = Self::SlowFlatten_Handle(
                    isolate,
                    internal_Cast_T_SourceLocation_520_d4b93::<ConsString, ConsString>(
                        string,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    allocation,
                );
                return result;
            }
            s = ConsString::first(cons.op_arrow());
            shape = StringShape::new_Tagged_String_(s);
        }
        if shape.IsThin() {
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
                &raw mut s,
                ThinString::actual(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Self, ThinString>(s, SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                ),
            );
        }
        Handle::<Self>::internal_new_T_Isolate_ptr_8d6f3(s, isolate)
    }
}
