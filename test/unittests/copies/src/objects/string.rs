// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-inl.h

use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::string::{ConsString, InternalizedString, String, StringShape, ThinString};
use crate::src::objects::tagged::Tagged;
use rt::{Place as _, Ptr, Text as _};

impl String {
    // Flattens the string.  Checks first inline to see if it is
    // necessary. The given `string` is in-place flattened, i.e. both
    //
    //   `t = String::flatten(s); s->is_flat()` and
    //   `t = String::flatten(s); t->is_flat()`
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
    // collector (see is_shortcut_candidate).

    /// Note that regexp_exec_internal currently relies on this to in-place flatten
    /// the input `string`.
    #[inline(always)]
    pub unsafe fn flatten_isolate_cons_string_direct_handle(
        isolate: Ptr<Isolate>,
        string: DirectHandle<ConsString>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let mut s = <Tagged<Self>>::from_tagged(string.deref());
        let mut shape = StringShape::new(s);
        // Shortcut already-flat strings.
        if shape.is_direct() {
            return <DirectHandle<Self>>::from_direct_handle_cons_string(string);
        }
        if shape.is_cons() {
            // DCHECK(!HeapLayout::in_any_shared_space(s));
            let cons = cast::<ConsString, Self, _, Tagged<ConsString>>(s);
            if !cons.is_flat() {
                // DCHECK_EQ(*string, s);
                let result =
                    Self::slow_flatten_direct_handle(isolate, cast::<ConsString, ConsString, _, _>(string), allocation);
                // DCHECK(result->is_flat());
                // DCHECK(string->is_flat());  // In-place flattened.
                return result;
            }
            s = cons.first();
            shape = StringShape::new(s);
        }
        if shape.is_thin() {
            s.assign::<InternalizedString, _>(cast::<ThinString, Self, _, Tagged<ThinString>>(s).actual());
            // DCHECK(!is_cons_string(s));
        }
        // DCHECK(s->is_flat());
        // DCHECK(string->is_flat());  // In-place flattened.
        <DirectHandle<Self>>::with_object(s, isolate)
    }

    #[inline(always)]
    pub unsafe fn flatten_isolate_cons_string_handle(
        isolate: Ptr<Isolate>,
        string: Handle_2<ConsString>,
        allocation: AllocationType,
    ) -> Handle_2<Self> {
        let mut s = <Tagged<Self>>::from_tagged(string.deref());
        let mut shape = StringShape::new(s);
        // Shortcut already-flat strings.
        if shape.is_direct() {
            return Handle_2::from_handle(string);
        }
        if shape.is_cons() {
            // DCHECK(!HeapLayout::in_any_shared_space(s));
            let cons = cast::<ConsString, Self, _, Tagged<ConsString>>(s);
            if !cons.is_flat() {
                // DCHECK_EQ(*string, s);
                let result =
                    Self::slow_flatten_handle(isolate, cast::<ConsString, ConsString, _, _>(string), allocation);
                // DCHECK(result->is_flat());
                // DCHECK(string->is_flat());  // In-place flattened.
                return result;
            }
            s = cons.first();
            shape = StringShape::new(s);
        }
        if shape.is_thin() {
            s.assign::<InternalizedString, _>(cast::<ThinString, Self, _, Tagged<ThinString>>(s).actual());
            // DCHECK(!is_cons_string(s));
        }
        // DCHECK(s->is_flat());
        // DCHECK(string->is_flat());  // In-place flattened.
        Handle_2::with_object(s, isolate)
    }
}
